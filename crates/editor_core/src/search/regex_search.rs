//! Module `editor_core::search::regex_search`.
//!
//! Domain responsibility: zero-dependency linear-time Thompson NFA regular
//! expression compiler, capture-group extractor, `rayon` parallel multi-line
//! buffer searcher, and `$0`..`$N` replacement expander.

use std::fmt::Write as _;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Configuration governing regex compilation and match collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegexOptions {
    pub case_sensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub max_results: usize,
    pub max_pattern_len: usize,
}

impl Default for RegexOptions {
    fn default() -> Self {
        Self {
            case_sensitive: true,
            multi_line: true,
            dot_matches_new_line: false,
            max_results: 5_000,
            max_pattern_len: 2_048,
        }
    }
}

/// Byte span of a single numbered capture group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegexCapture {
    pub start: usize,
    pub end: usize,
}

/// Buffer match entry containing line/column coordinates and optional captures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegexMatch {
    pub byte_start: usize,
    pub byte_end: usize,
    /// 0-based line number.
    pub line: usize,
    /// 0-based UTF-8 byte column within the line.
    pub col: usize,
    pub captures: Vec<Option<RegexCapture>>,
    pub line_preview: String,
}

/// Output returned by [`CompiledRegex::replace_all`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegexReplaceResult {
    pub text: String,
    pub replaced_count: usize,
}

#[derive(Debug, Clone)]
enum CharMatcher {
    Literal(char),
    Any,
    Class {
        negated: bool,
        ranges: Vec<(char, char)>,
        digits: bool,
        words: bool,
        spaces: bool,
    },
    Digit,
    NonDigit,
    Word,
    NonWord,
    Space,
    NonSpace,
}

impl CharMatcher {
    fn matches(&self, ch: char, case_sensitive: bool, dot_newline: bool) -> bool {
        match self {
            Self::Literal(target) => chars_eq(ch, *target, case_sensitive),
            Self::Any => dot_newline || (ch != '\n' && ch != '\r'),
            Self::Digit => ch.is_ascii_digit(),
            Self::NonDigit => !ch.is_ascii_digit(),
            Self::Word => ch.is_alphanumeric() || ch == '_',
            Self::NonWord => !(ch.is_alphanumeric() || ch == '_'),
            Self::Space => ch.is_whitespace(),
            Self::NonSpace => !ch.is_whitespace(),
            Self::Class {
                negated,
                ranges,
                digits,
                words,
                spaces,
            } => {
                let mut hit = (*digits && ch.is_ascii_digit())
                    || (*words && (ch.is_alphanumeric() || ch == '_'))
                    || (*spaces && ch.is_whitespace());
                if !hit {
                    for &(lo, hi) in ranges {
                        if in_char_range(ch, lo, hi, case_sensitive) {
                            hit = true;
                            break;
                        }
                    }
                }
                if *negated {
                    !hit
                } else {
                    hit
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
enum Ast {
    Empty,
    Matcher(CharMatcher),
    AnchorStart,
    AnchorEnd,
    WordBoundary { negated: bool },
    Concat(Vec<Ast>),
    Alt(Vec<Ast>),
    Group { index: usize, inner: Box<Ast> },
    NonCapturing(Box<Ast>),
    Repeat {
        inner: Box<Ast>,
        min: usize,
        max: Option<usize>,
        greedy: bool,
    },
}

#[derive(Debug, Clone)]
enum NfaState {
    Match,
    Jump(usize),
    Split(usize, usize),
    Consume { matcher: CharMatcher, next: usize },
    Save { slot: usize, next: usize },
    AssertStart { next: usize },
    AssertEnd { next: usize },
    AssertWordBoundary { negated: bool, next: usize },
}

/// Linear-time Thompson NFA compiled regular expression engine.
#[derive(Debug, Clone)]
pub struct CompiledRegex {
    pattern: String,
    options: RegexOptions,
    states: Vec<NfaState>,
    start_state: usize,
    capture_count: usize,
}

impl CompiledRegex {
    /// Compiles `pattern` into a deterministic Thompson NFA bytecode graph.
    pub fn compile(pattern: &str, options: RegexOptions) -> Result<Self> {
        if pattern.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "regex pattern must not be empty".to_owned(),
            ));
        }
        if pattern.len() > options.max_pattern_len {
            return Err(EditorCoreError::InvalidState(format!(
                "regex pattern length {} exceeds maximum {}",
                pattern.len(),
                options.max_pattern_len
            )));
        }

        let mut parser = Parser::new(pattern);
        let ast = parser.parse_alternation()?;
        if !parser.is_eof() {
            return Err(EditorCoreError::InvalidState(format!(
                "unexpected trailing regex token at byte {}",
                parser.pos
            )));
        }
        let capture_count = parser.next_group;
        let wrapped = Ast::Group {
            index: 0,
            inner: Box::new(ast),
        };

        let mut compiler = NfaCompiler::default();
        let (start_state, end_state) = compiler.compile_ast(&wrapped);
        compiler.patch(end_state, compiler.states.len());
        compiler.states.push(NfaState::Match);

        debug!(
            target: "editor_core",
            states = compiler.states.len(),
            captures = capture_count,
            "compiled regex Thompson NFA"
        );

        Ok(Self {
            pattern: pattern.to_owned(),
            options,
            states: compiler.states,
            start_state,
            capture_count,
        })
    }

    /// Original regex source pattern.
    #[must_use]
    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// Number of capture groups including group `0` (entire match).
    #[must_use]
    pub const fn capture_count(&self) -> usize {
        self.capture_count
    }

    /// Searches a single line or slice starting at `start_byte` and returns `(end_byte, captures)`.
    #[must_use]
    pub fn match_at(&self, text: &str, start_byte: usize) -> Option<Vec<Option<RegexCapture>>> {
        let slots = self.capture_count * 2;
        let mut current: Vec<(usize, Vec<Option<usize>>)> = Vec::new();
        let mut initial_caps = vec![None; slots];
        self.add_epsilon(text, start_byte, self.start_state, &mut initial_caps, &mut current);

        let mut best_match: Option<Vec<Option<usize>>> = None;
        for (state_id, caps) in &current {
            if matches!(self.states[*state_id], NfaState::Match) {
                best_match = Some(caps.clone());
                break;
            }
        }

        let mut byte_idx = start_byte;
        for ch in text[start_byte..].chars() {
            if current.is_empty() {
                break;
            }
            let next_byte = byte_idx + ch.len_utf8();
            let mut next_threads: Vec<(usize, Vec<Option<usize>>)> = Vec::new();

            for (state_id, caps) in current {
                if let NfaState::Consume { ref matcher, next } = self.states[state_id] {
                    if matcher.matches(ch, self.options.case_sensitive, self.options.dot_matches_new_line) {
                        let mut cloned = caps;
                        self.add_epsilon(text, next_byte, next, &mut cloned, &mut next_threads);
                    }
                }
            }

            for (state_id, caps) in &next_threads {
                if matches!(self.states[*state_id], NfaState::Match) {
                    best_match = Some(caps.clone());
                    break;
                }
            }

            current = next_threads;
            byte_idx = next_byte;
        }

        best_match.map(|raw| {
            (0..self.capture_count)
                .map(|g| match (raw.get(g * 2).copied().flatten(), raw.get(g * 2 + 1).copied().flatten()) {
                    (Some(s), Some(e)) if s <= e => Some(RegexCapture { start: s, end: e }),
                    _ => None,
                })
                .collect()
        })
    }

    /// Finds the leftmost-first match in `text` starting at or after byte `from`.
    #[must_use]
    pub fn find_from(&self, text: &str, from: usize) -> Option<Vec<Option<RegexCapture>>> {
        if from > text.len() || !text.is_char_boundary(from) {
            return None;
        }
        let mut idx = from;
        loop {
            if let Some(caps) = self.match_at(text, idx) {
                return Some(caps);
            }
            if idx >= text.len() {
                return None;
            }
            let ch = text[idx..].chars().next()?;
            idx += ch.len_utf8();
        }
    }

    /// Collects all non-overlapping matches across lines in document order.
    #[must_use]
    pub fn find_all(&self, haystack: &str) -> Vec<RegexMatch> {
        let mut matches = Vec::new();
        let mut line_start = 0usize;

        for (line_idx, raw_line) in haystack.split('\n').enumerate() {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            self.scan_line(line, line_idx, line_start, &mut matches);
            if matches.len() >= self.options.max_results {
                matches.truncate(self.options.max_results);
                break;
            }
            line_start = line_start.saturating_add(raw_line.len()).saturating_add(1);
        }

        matches
    }

    /// Performs parallel multi-line regex scanning via `rayon`, preserving document order.
    #[must_use]
    pub fn find_all_parallel(&self, haystack: &str) -> Vec<RegexMatch> {
        let mut lines: Vec<(usize, usize, &str)> = Vec::new();
        let mut offset = 0usize;
        for (idx, raw) in haystack.split('\n').enumerate() {
            let trimmed = raw.strip_suffix('\r').unwrap_or(raw);
            lines.push((idx, offset, trimmed));
            offset = offset.saturating_add(raw.len()).saturating_add(1);
        }

        let per_line: Vec<Vec<RegexMatch>> = lines
            .par_iter()
            .map(|&(line_idx, line_start, line)| {
                let mut local = Vec::new();
                self.scan_line(line, line_idx, line_start, &mut local);
                local
            })
            .collect();

        let mut out = Vec::new();
        for batch in per_line {
            for hit in batch {
                out.push(hit);
                if out.len() >= self.options.max_results {
                    return out;
                }
            }
        }
        out
    }

    /// Replaces all non-overlapping matches in `haystack`, expanding `$0`..`$9` and `$$`.
    #[must_use]
    pub fn replace_all(&self, haystack: &str, template: &str) -> RegexReplaceResult {
        let mut out = String::with_capacity(haystack.len());
        let mut cursor = 0usize;
        let mut count = 0usize;

        while cursor <= haystack.len() {
            let Some(caps) = self.find_from(haystack, cursor) else {
                break;
            };
            let Some(full) = caps.first().and_then(|c| *c) else {
                break;
            };

            out.push_str(&haystack[cursor..full.start]);
            expand_template(template, haystack, &caps, &mut out);
            count += 1;

            if full.end == full.start {
                if full.end >= haystack.len() {
                    cursor = haystack.len() + 1;
                    break;
                }
                if let Some(ch) = haystack[full.end..].chars().next() {
                    let next_pos = full.end + ch.len_utf8();
                    out.push_str(&haystack[full.end..next_pos]);
                    cursor = next_pos;
                } else {
                    break;
                }
            } else {
                cursor = full.end;
            }
        }

        if cursor <= haystack.len() {
            out.push_str(&haystack[cursor..]);
        }

        RegexReplaceResult {
            text: out,
            replaced_count: count,
        }
    }

    fn scan_line(&self, line: &str, line_idx: usize, line_start: usize, out: &mut Vec<RegexMatch>) {
        let mut pos = 0usize;
        while pos <= line.len() {
            let Some(caps) = self.find_from(line, pos) else {
                break;
            };
            let Some(full) = caps.first().and_then(|c| *c) else {
                break;
            };
            let global_caps = caps
                .into_iter()
                .map(|opt| {
                    opt.map(|c| RegexCapture {
                        start: line_start.saturating_add(c.start),
                        end: line_start.saturating_add(c.end),
                    })
                })
                .collect();

            out.push(RegexMatch {
                byte_start: line_start.saturating_add(full.start),
                byte_end: line_start.saturating_add(full.end),
                line: line_idx,
                col: full.start,
                captures: global_caps,
                line_preview: line.to_owned(),
            });

            if out.len() >= self.options.max_results {
                break;
            }
            if full.end == full.start {
                if full.end >= line.len() {
                    break;
                }
                let Some(ch) = line[full.end..].chars().next() else {
                    break;
                };
                pos = full.end + ch.len_utf8();
            } else {
                pos = full.end;
            }
        }
    }

    fn add_epsilon(
        &self,
        text: &str,
        byte_pos: usize,
        state_id: usize,
        caps: &mut Vec<Option<usize>>,
        threads: &mut Vec<(usize, Vec<Option<usize>>)>,
    ) {
        let mut visited_zero = Vec::new();
        self.add_epsilon_rec(text, byte_pos, state_id, caps, threads, &mut visited_zero);
    }

    fn add_epsilon_rec(
        &self,
        text: &str,
        byte_pos: usize,
        state_id: usize,
        caps: &mut Vec<Option<usize>>,
        threads: &mut Vec<(usize, Vec<Option<usize>>)>,
        visited: &mut Vec<usize>,
    ) {
        if visited.contains(&state_id) {
            return;
        }
        visited.push(state_id);

        match &self.states[state_id] {
            NfaState::Jump(next) => {
                self.add_epsilon_rec(text, byte_pos, *next, caps, threads, visited);
            }
            NfaState::Split(first, second) => {
                let mut left_caps = caps.clone();
                self.add_epsilon_rec(text, byte_pos, *first, &mut left_caps, threads, visited);
                self.add_epsilon_rec(text, byte_pos, *second, caps, threads, visited);
            }
            NfaState::Save { slot, next } => {
                let prev = caps.get(*slot).copied().flatten();
                if *slot < caps.len() {
                    caps[*slot] = Some(byte_pos);
                }
                self.add_epsilon_rec(text, byte_pos, *next, caps, threads, visited);
                if *slot < caps.len() {
                    caps[*slot] = prev;
                }
            }
            NfaState::AssertStart { next } => {
                let at_start = byte_pos == 0
                    || (self.options.multi_line && text[..byte_pos].ends_with('\n'));
                if at_start {
                    self.add_epsilon_rec(text, byte_pos, *next, caps, threads, visited);
                }
            }
            NfaState::AssertEnd { next } => {
                let at_end = byte_pos == text.len()
                    || (self.options.multi_line && text[byte_pos..].starts_with('\n'));
                if at_end {
                    self.add_epsilon_rec(text, byte_pos, *next, caps, threads, visited);
                }
            }
            NfaState::AssertWordBoundary { negated, next } => {
                let left_word = text[..byte_pos]
                    .chars()
                    .next_back()
                    .is_some_and(is_word_char);
                let right_word = text[byte_pos..].chars().next().is_some_and(is_word_char);
                let is_boundary = left_word != right_word;
                if is_boundary != *negated {
                    self.add_epsilon_rec(text, byte_pos, *next, caps, threads, visited);
                }
            }
            NfaState::Consume { .. } | NfaState::Match => {
                if !threads.iter().any(|(existing, _)| *existing == state_id) {
                    threads.push((state_id, caps.clone()));
                }
            }
        }
    }
}

fn expand_template(template: &str, haystack: &str, caps: &[Option<RegexCapture>], out: &mut String) {
    let bytes = template.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() {
            let next = bytes[i + 1];
            if next == b'$' {
                out.push('$');
                i += 2;
                continue;
            }
            if next.is_ascii_digit() {
                let group_idx = (next - b'0') as usize;
                if let Some(Some(cap)) = caps.get(group_idx) {
                    out.push_str(&haystack[cap.start..cap.end]);
                }
                i += 2;
                continue;
            }
        }
        if let Some(ch) = template[i..].chars().next() {
            let _ = out.write_char(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    next_group: usize,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            next_group: 1,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn parse_alternation(&mut self) -> Result<Ast> {
        let mut branches = vec![self.parse_concat()?];
        while self.peek() == Some('|') {
            self.bump();
            branches.push(self.parse_concat()?);
        }
        if branches.len() == 1 {
            Ok(branches.into_iter().next().unwrap_or(Ast::Empty))
        } else {
            Ok(Ast::Alt(branches))
        }
    }

    fn parse_concat(&mut self) -> Result<Ast> {
        let mut items = Vec::new();
        while let Some(ch) = self.peek() {
            if ch == '|' || ch == ')' {
                break;
            }
            items.push(self.parse_quantified()?);
        }
        if items.is_empty() {
            Ok(Ast::Empty)
        } else if items.len() == 1 {
            Ok(items.into_iter().next().unwrap_or(Ast::Empty))
        } else {
            Ok(Ast::Concat(items))
        }
    }

    fn parse_quantified(&mut self) -> Result<Ast> {
        let mut atom = self.parse_atom()?;
        loop {
            let Some(ch) = self.peek() else {
                break;
            };
            let (min, max) = match ch {
                '*' => {
                    self.bump();
                    (0, None)
                }
                '+' => {
                    self.bump();
                    (1, None)
                }
                '?' => {
                    self.bump();
                    (0, Some(1))
                }
                '{' => {
                    self.bump();
                    self.parse_brace_bounds()?
                }
                _ => break,
            };
            let greedy = if self.peek() == Some('?') {
                self.bump();
                false
            } else {
                true
            };
            atom = Ast::Repeat {
                inner: Box::new(atom),
                min,
                max,
                greedy,
            };
        }
        Ok(atom)
    }

    fn parse_brace_bounds(&mut self) -> Result<(usize, Option<usize>)> {
        let min = self.parse_digits()?;
        let max = match self.peek() {
            Some('}') => {
                self.bump();
                Some(min)
            }
            Some(',') => {
                self.bump();
                if self.peek() == Some('}') {
                    self.bump();
                    None
                } else {
                    let upper = self.parse_digits()?;
                    if self.bump() != Some('}') {
                        return Err(EditorCoreError::InvalidState(
                            "unterminated quantifier '{m,n}'".to_owned(),
                        ));
                    }
                    if upper < min {
                        return Err(EditorCoreError::InvalidState(
                            "quantifier upper bound must be >= lower bound".to_owned(),
                        ));
                    }
                    Some(upper)
                }
            }
            _ => {
                return Err(EditorCoreError::InvalidState(
                    "malformed '{...}' quantifier in regex".to_owned(),
                ));
            }
        };
        Ok((min, max))
    }

    fn parse_digits(&mut self) -> Result<usize> {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                self.bump();
            } else {
                break;
            }
        }
        let slice = &self.src[start..self.pos];
        slice.parse::<usize>().map_err(|_| {
            EditorCoreError::InvalidState("expected integer inside '{...}' quantifier".to_owned())
        })
    }

    fn parse_atom(&mut self) -> Result<Ast> {
        let ch = self.bump().ok_or_else(|| {
            EditorCoreError::InvalidState("unexpected end of regex".to_owned())
        })?;
        match ch {
            '.' => Ok(Ast::Matcher(CharMatcher::Any)),
            '^' => Ok(Ast::AnchorStart),
            '$' => Ok(Ast::AnchorEnd),
            '[' => self.parse_class(),
            '(' => {
                if self.src[self.pos..].starts_with("?:") {
                    self.pos += 2;
                    let inner = self.parse_alternation()?;
                    if self.bump() != Some(')') {
                        return Err(EditorCoreError::InvalidState(
                            "unclosed non-capturing group '(?:'".to_owned(),
                        ));
                    }
                    Ok(Ast::NonCapturing(Box::new(inner)))
                } else {
                    let index = self.next_group;
                    self.next_group = self.next_group.saturating_add(1);
                    let inner = self.parse_alternation()?;
                    if self.bump() != Some(')') {
                        return Err(EditorCoreError::InvalidState(
                            "unclosed capture group '('".to_owned(),
                        ));
                    }
                    Ok(Ast::Group {
                        index,
                        inner: Box::new(inner),
                    })
                }
            }
            '\\' => self.parse_escape_atom(),
            '*' | '+' | '?' | '{' => Err(EditorCoreError::InvalidState(format!(
                "quantifier '{ch}' without preceding atom"
            ))),
            literal => Ok(Ast::Matcher(CharMatcher::Literal(literal))),
        }
    }

    fn parse_escape_atom(&mut self) -> Result<Ast> {
        let esc = self.bump().ok_or_else(|| {
            EditorCoreError::InvalidState("dangling trailing '\\' in regex".to_owned())
        })?;
        match esc {
            'd' => Ok(Ast::Matcher(CharMatcher::Digit)),
            'D' => Ok(Ast::Matcher(CharMatcher::NonDigit)),
            'w' => Ok(Ast::Matcher(CharMatcher::Word)),
            'W' => Ok(Ast::Matcher(CharMatcher::NonWord)),
            's' => Ok(Ast::Matcher(CharMatcher::Space)),
            'S' => Ok(Ast::Matcher(CharMatcher::NonSpace)),
            'b' => Ok(Ast::WordBoundary { negated: false }),
            'B' => Ok(Ast::WordBoundary { negated: true }),
            'n' => Ok(Ast::Matcher(CharMatcher::Literal('\n'))),
            'r' => Ok(Ast::Matcher(CharMatcher::Literal('\r'))),
            't' => Ok(Ast::Matcher(CharMatcher::Literal('\t'))),
            other => Ok(Ast::Matcher(CharMatcher::Literal(other))),
        }
    }

    fn parse_class(&mut self) -> Result<Ast> {
        let negated = if self.peek() == Some('^') {
            self.bump();
            true
        } else {
            false
        };
        let mut ranges = Vec::new();
        let mut digits = false;
        let mut words = false;
        let mut spaces = false;
        let mut first = true;

        while let Some(ch) = self.bump() {
            if ch == ']' && !first {
                return Ok(Ast::Matcher(CharMatcher::Class {
                    negated,
                    ranges,
                    digits,
                    words,
                    spaces,
                }));
            }
            first = false;

            let start_char = if ch == '\\' {
                let esc = self.bump().ok_or_else(|| {
                    EditorCoreError::InvalidState("dangling escape inside '[...]'".to_owned())
                })?;
                match esc {
                    'd' => {
                        digits = true;
                        continue;
                    }
                    'w' => {
                        words = true;
                        continue;
                    }
                    's' => {
                        spaces = true;
                        continue;
                    }
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                }
            } else {
                ch
            };

            if self.peek() == Some('-') && !self.src[self.pos + 1..].starts_with(']') {
                self.bump();
                let end_raw = self.bump().ok_or_else(|| {
                    EditorCoreError::InvalidState("unclosed character range in '[...]'".to_owned())
                })?;
                let end_char = if end_raw == '\\' {
                    self.bump().ok_or_else(|| {
                        EditorCoreError::InvalidState("dangling escape in range".to_owned())
                    })?
                } else {
                    end_raw
                };
                if end_char < start_char {
                    return Err(EditorCoreError::InvalidState(
                        "character class range is reversed".to_owned(),
                    ));
                }
                ranges.push((start_char, end_char));
            } else {
                ranges.push((start_char, start_char));
            }
        }

        Err(EditorCoreError::InvalidState(
            "unclosed character class '['".to_owned(),
        ))
    }
}

#[derive(Default)]
struct NfaCompiler {
    states: Vec<NfaState>,
}

impl NfaCompiler {
    fn alloc(&mut self, state: NfaState) -> usize {
        let id = self.states.len();
        self.states.push(state);
        id
    }

    fn patch(&mut self, state_id: usize, target: usize) {
        if let Some(state) = self.states.get_mut(state_id) {
            match state {
                NfaState::Jump(next)
                | NfaState::Consume { next, .. }
                | NfaState::Save { next, .. }
                | NfaState::AssertStart { next }
                | NfaState::AssertEnd { next }
                | NfaState::AssertWordBoundary { next, .. } => *next = target,
                NfaState::Split(_, second) => *second = target,
                NfaState::Match => {}
            }
        }
    }

    fn compile_ast(&mut self, ast: &Ast) -> (usize, usize) {
        match ast {
            Ast::Empty => {
                let s = self.alloc(NfaState::Jump(usize::MAX));
                (s, s)
            }
            Ast::Matcher(matcher) => {
                let s = self.alloc(NfaState::Consume {
                    matcher: matcher.clone(),
                    next: usize::MAX,
                });
                (s, s)
            }
            Ast::AnchorStart => {
                let s = self.alloc(NfaState::AssertStart { next: usize::MAX });
                (s, s)
            }
            Ast::AnchorEnd => {
                let s = self.alloc(NfaState::AssertEnd { next: usize::MAX });
                (s, s)
            }
            Ast::WordBoundary { negated } => {
                let s = self.alloc(NfaState::AssertWordBoundary {
                    negated: *negated,
                    next: usize::MAX,
                });
                (s, s)
            }
            Ast::Concat(parts) => {
                let mut iter = parts.iter();
                let Some(first) = iter.next() else {
                    return self.compile_ast(&Ast::Empty);
                };
                let (start, mut tail) = self.compile_ast(first);
                for part in iter {
                    let (p_start, p_end) = self.compile_ast(part);
                    self.patch(tail, p_start);
                    tail = p_end;
                }
                (start, tail)
            }
            Ast::Alt(branches) => {
                let mut iter = branches.iter();
                let Some(first) = iter.next() else {
                    return self.compile_ast(&Ast::Empty);
                };
                let (mut curr_start, curr_end) = self.compile_ast(first);
                let join = self.alloc(NfaState::Jump(usize::MAX));
                self.patch(curr_end, join);

                for branch in iter {
                    let (b_start, b_end) = self.compile_ast(branch);
                    self.patch(b_end, join);
                    curr_start = self.alloc(NfaState::Split(curr_start, b_start));
                }
                (curr_start, join)
            }
            Ast::Group { index, inner } => {
                let open = self.alloc(NfaState::Save {
                    slot: index * 2,
                    next: usize::MAX,
                });
                let (in_start, in_end) = self.compile_ast(inner);
                let close = self.alloc(NfaState::Save {
                    slot: index * 2 + 1,
                    next: usize::MAX,
                });
                self.patch(open, in_start);
                self.patch(in_end, close);
                (open, close)
            }
            Ast::NonCapturing(inner) => self.compile_ast(inner),
            Ast::Repeat {
                inner,
                min,
                max,
                greedy,
            } => {
                let mut head: Option<(usize, usize)> = None;
                for _ in 0..*min {
                    let (s, e) = self.compile_ast(inner);
                    head = match head {
                        None => Some((s, e)),
                        Some((hs, he)) => {
                            self.patch(he, s);
                            Some((hs, e))
                        }
                    };
                }

                let opt_frag = match max {
                    None => {
                        let (body_s, body_e) = self.compile_ast(inner);
                        let exit = self.alloc(NfaState::Jump(usize::MAX));
                        let split = if *greedy {
                            self.alloc(NfaState::Split(body_s, exit))
                        } else {
                            self.alloc(NfaState::Split(exit, body_s))
                        };
                        self.patch(body_e, split);
                        Some((split, exit))
                    }
                    Some(upper) => {
                        let remaining = upper.saturating_sub(*min);
                        let mut tail_opt: Option<(usize, usize)> = None;
                        for _ in 0..remaining {
                            let (body_s, body_e) = self.compile_ast(inner);
                            let exit = self.alloc(NfaState::Jump(usize::MAX));
                            let split = if *greedy {
                                self.alloc(NfaState::Split(body_s, exit))
                            } else {
                                self.alloc(NfaState::Split(exit, body_s))
                            };
                            let join = self.alloc(NfaState::Jump(usize::MAX));
                            self.patch(body_e, join);
                            self.patch(exit, join);
                            tail_opt = match tail_opt {
                                None => Some((split, join)),
                                Some((ts, te)) => {
                                    self.patch(te, split);
                                    Some((ts, join))
                                }
                            };
                        }
                        tail_opt
                    }
                };

                match (head, opt_frag) {
                    (Some((hs, he)), Some((os, oe))) => {
                        self.patch(he, os);
                        (hs, oe)
                    }
                    (Some(h), None) => h,
                    (None, Some(o)) => o,
                    (None, None) => self.compile_ast(&Ast::Empty),
                }
            }
        }
    }
}

fn chars_eq(a: char, b: char, case_sensitive: bool) -> bool {
    if case_sensitive {
        a == b
    } else {
        a.to_lowercase().eq(b.to_lowercase())
    }
}

fn in_char_range(ch: char, lo: char, hi: char, case_sensitive: bool) -> bool {
    if case_sensitive {
        ch >= lo && ch <= hi
    } else {
        let lower_ch = ch.to_ascii_lowercase();
        let lower_lo = lo.to_ascii_lowercase();
        let lower_hi = hi.to_ascii_lowercase();
        (ch >= lo && ch <= hi) || (lower_ch >= lower_lo && lower_ch <= lower_hi)
    }
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_captures_alternation_and_replaces_templates() -> Result<()> {
        let re = CompiledRegex::compile(r"fn\s+([a-zA-Z_]\w*)\(([^)]*)\)", RegexOptions::default())?;
        let text = "pub fn render_frame(ctx: &Ctx) {}\nfn idle() {}";
        let hits = re.find_all_parallel(text);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].line, 0);
        let cap1 = hits[0].captures[1].ok_or_else(|| EditorCoreError::InvalidState("missing cap".to_owned()))?;
        assert_eq!(&text[cap1.start..cap1.end], "render_frame");

        let replaced = re.replace_all(text, "async fn $1($2)");
        assert_eq!(replaced.replaced_count, 2);
        assert!(replaced.text.contains("async fn render_frame(ctx: &Ctx)"));
        Ok(())
    }

    #[test]
    fn supports_case_insensitive_quantifiers_and_word_boundaries() -> Result<()> {
        let opts = RegexOptions {
            case_sensitive: false,
            ..RegexOptions::default()
        };
        let re = CompiledRegex::compile(r"\berr(?:or)?_[0-9]{2,3}\b", opts)?;
        let hits = re.find_all("ERROR_42 err_100 error_1 error_1234");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].col, 0);
        assert_eq!(hits[1].col, 9);
        Ok(())
    }

    #[test]
    fn rejects_malformed_patterns_cleanly() {
        assert!(CompiledRegex::compile("", RegexOptions::default()).is_err());
        assert!(CompiledRegex::compile("(unclosed", RegexOptions::default()).is_err());
        assert!(CompiledRegex::compile("[z-a]", RegexOptions::default()).is_err());
        assert!(CompiledRegex::compile("*leading", RegexOptions::default()).is_err());
    }
}
