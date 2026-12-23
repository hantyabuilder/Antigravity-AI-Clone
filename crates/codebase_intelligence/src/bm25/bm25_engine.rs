//! Module `codebase_intelligence::bm25::bm25_engine`.
//!
//! Domain responsibility: code-aware Okapi BM25+ lexical index supporting
//! camelCase/snake_case identifier tokenization, incremental updates,
//! field-length normalization, and parallel `rayon` scoring.

use crate::error::{CodebaseIntelligenceError, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use tracing::debug;

/// Tuning parameters for Okapi BM25+ ranking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bm25Config {
    /// Term-frequency saturation parameter (typical range 1.2..=2.0).
    pub k1: f64,
    /// Document-length normalization strength (0.0 disables, 1.0 full).
    pub b: f64,
    /// BM25+ lower-bound additive delta preventing zero score on long files.
    pub delta: f64,
    /// Optional multiplier applied when all query terms appear verbatim.
    pub exact_match_boost: f64,
    /// Minimum token length accepted by the tokenizer.
    pub min_token_len: usize,
    /// Maximum indexed documents before callers must evict or shard.
    pub max_documents: usize,
}

impl Default for Bm25Config {
    fn default() -> Self {
        Self {
            k1: 1.2,
            b: 0.75,
            delta: 0.5,
            exact_match_boost: 1.15,
            min_token_len: 2,
            max_documents: 250_000,
        }
    }
}

/// Ranked search result produced by [`Bm25Engine::search`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bm25Hit {
    /// Caller-supplied document identifier (typically workspace-relative path).
    pub doc_id: String,
    /// Computed BM25+ relevance score.
    pub score: f64,
    /// Distinct query terms that matched this document.
    pub matched_terms: usize,
    /// Number of indexed tokens in the matched document.
    pub doc_len: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct IndexedDocument {
    doc_id: String,
    len: usize,
    term_freqs: HashMap<String, u32>,
}

/// Incremental code-aware BM25+ inverted index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bm25Engine {
    config: Bm25Config,
    docs: BTreeMap<String, IndexedDocument>,
    postings: HashMap<String, HashMap<String, u32>>,
    total_tokens: usize,
}

impl Bm25Engine {
    /// Validates parameters and creates an empty BM25+ index.
    pub fn new(config: Bm25Config) -> Result<Self> {
        if !config.k1.is_finite() || config.k1 < 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 k1 must be a finite non-negative number".to_owned(),
            ));
        }
        if !config.b.is_finite() || !(0.0..=1.0).contains(&config.b) {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 b must be within [0.0, 1.0]".to_owned(),
            ));
        }
        if !config.delta.is_finite() || config.delta < 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 delta must be a finite non-negative number".to_owned(),
            ));
        }
        if !config.exact_match_boost.is_finite() || config.exact_match_boost < 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 exact_match_boost must be >= 1.0".to_owned(),
            ));
        }
        if config.max_documents == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 max_documents must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "codebase_intelligence",
            k1 = config.k1,
            b = config.b,
            delta = config.delta,
            "initialized BM25+ index"
        );
        Ok(Self {
            config,
            docs: BTreeMap::new(),
            postings: HashMap::new(),
            total_tokens: 0,
        })
    }

    /// Inserts or replaces a document in the inverted index.
    pub fn upsert_document(&mut self, doc_id: &str, text: &str) -> Result<usize> {
        if doc_id.trim().is_empty() {
            return Err(CodebaseIntelligenceError::InvalidState(
                "document id must not be empty".to_owned(),
            ));
        }
        if !self.docs.contains_key(doc_id) && self.docs.len() >= self.config.max_documents {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "BM25 index reached max_documents ({})",
                self.config.max_documents
            )));
        }

        self.remove_document(doc_id);

        let tokens = tokenize_code(text, self.config.min_token_len);
        let doc_len = tokens.len();
        let mut term_freqs: HashMap<String, u32> = HashMap::new();
        for tok in tokens {
            let entry = term_freqs.entry(tok).or_insert(0);
            *entry = entry.saturating_add(1);
        }

        for (term, freq) in &term_freqs {
            self.postings
                .entry(term.clone())
                .or_default()
                .insert(doc_id.to_owned(), *freq);
        }

        self.total_tokens = self.total_tokens.saturating_add(doc_len);
        self.docs.insert(
            doc_id.to_owned(),
            IndexedDocument {
                doc_id: doc_id.to_owned(),
                len: doc_len,
                term_freqs,
            },
        );
        Ok(doc_len)
    }

    /// Removes a document and prunes empty posting lists.
    pub fn remove_document(&mut self, doc_id: &str) -> bool {
        let Some(existing) = self.docs.remove(doc_id) else {
            return false;
        };
        self.total_tokens = self.total_tokens.saturating_sub(existing.len);
        for term in existing.term_freqs.keys() {
            let mut drop_term = false;
            if let Some(plist) = self.postings.get_mut(term) {
                plist.remove(doc_id);
                drop_term = plist.is_empty();
            }
            if drop_term {
                self.postings.remove(term);
            }
        }
        true
    }

    /// Number of indexed documents.
    #[must_use]
    pub fn doc_count(&self) -> usize {
        self.docs.len()
    }

    /// Number of distinct terms stored in the inverted index.
    #[must_use]
    pub fn term_count(&self) -> usize {
        self.postings.len()
    }

    /// Average token length across indexed documents.
    #[must_use]
    pub fn avg_doc_len(&self) -> f64 {
        if self.docs.is_empty() {
            0.0
        } else {
            (self.total_tokens as f64) / (self.docs.len() as f64)
        }
    }

    /// Executes a BM25+ query and returns up to `limit` hits sorted descending by score.
    #[must_use]
    pub fn search(&self, query: &str, limit: usize) -> Vec<Bm25Hit> {
        if limit == 0 || self.docs.is_empty() {
            return Vec::new();
        }
        let mut query_terms = tokenize_code(query, self.config.min_token_len);
        query_terms.sort();
        query_terms.dedup();
        if query_terms.is_empty() {
            return Vec::new();
        }

        let n_docs = self.docs.len() as f64;
        let avgdl = self.avg_doc_len().max(1.0);
        let term_idfs: Vec<(String, f64, &HashMap<String, u32>)> = query_terms
            .iter()
            .filter_map(|term| {
                let plist = self.postings.get(term)?;
                let df = plist.len() as f64;
                let idf = ((n_docs + 1.0) / df).ln();
                Some((term.clone(), idf, plist))
            })
            .collect();

        if term_idfs.is_empty() {
            return Vec::new();
        }

        let mut candidate_ids: Vec<&String> = term_idfs
            .iter()
            .flat_map(|(_, _, plist)| plist.keys())
            .collect();
        candidate_ids.sort_unstable();
        candidate_ids.dedup();

        let total_query_terms = query_terms.len();
        let k1 = self.config.k1;
        let b = self.config.b;
        let delta = self.config.delta;
        let boost = self.config.exact_match_boost;

        let mut hits: Vec<Bm25Hit> = candidate_ids
            .par_iter()
            .filter_map(|doc_id| {
                let doc = self.docs.get(*doc_id)?;
                let doc_len = doc.len as f64;
                let norm = k1 * (1.0 - b + b * (doc_len / avgdl));
                let mut score = 0.0;
                let mut matched_terms = 0usize;

                for (_, idf, plist) in &term_idfs {
                    if let Some(&tf_raw) = plist.get(*doc_id) {
                        let tf = tf_raw as f64;
                        let denom = tf + norm;
                        let tf_component = if denom > 0.0 {
                            (tf * (k1 + 1.0)) / denom + delta
                        } else {
                            delta
                        };
                        score += *idf * tf_component;
                        matched_terms = matched_terms.saturating_add(1);
                    }
                }

                if matched_terms == 0 {
                    return None;
                }
                if matched_terms == total_query_terms && total_query_terms > 1 {
                    score *= boost;
                }

                Some(Bm25Hit {
                    doc_id: doc.doc_id.clone(),
                    score,
                    matched_terms,
                    doc_len: doc.len,
                })
            })
            .collect();

        hits.sort_by(|a, b_hit| {
            b_hit
                .score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.doc_id.cmp(&b_hit.doc_id))
        });
        hits.truncate(limit);
        hits
    }

    /// Exports the index state as JSON for warm restarts.
    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }

    /// Restores a previously persisted index from JSON.
    pub fn from_json(payload: &str) -> Result<Self> {
        let engine: Self = serde_json::from_str(payload)?;
        Ok(engine)
    }
}

/// Splits source code into normalized lowercase tokens handling camelCase,
/// acronyms, snake_case, and path/punctuation boundaries.
#[must_use]
pub fn tokenize_code(input: &str, min_len: usize) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut prev_is_lower_or_digit = false;
    let chars: Vec<char> = input.chars().collect();

    for (idx, &ch) in chars.iter().enumerate() {
        if !ch.is_alphanumeric() {
            flush_token(&mut current, min_len, &mut tokens);
            prev_is_lower_or_digit = false;
            continue;
        }

        let next_is_lower = chars.get(idx + 1).is_some_and(|c| c.is_lowercase());
        let is_camel_boundary = ch.is_uppercase()
            && !current.is_empty()
            && (prev_is_lower_or_digit || next_is_lower);

        if is_camel_boundary {
            flush_token(&mut current, min_len, &mut tokens);
        }

        for lower in ch.to_lowercase() {
            current.push(lower);
        }
        prev_is_lower_or_digit = ch.is_lowercase() || ch.is_ascii_digit();
    }

    flush_token(&mut current, min_len, &mut tokens);
    tokens
}

fn flush_token(current: &mut String, min_len: usize, out: &mut Vec<String>) {
    if current.chars().count() >= min_len {
        out.push(std::mem::take(current));
    } else {
        current.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_splits_camel_acronym_and_snake_case() {
        let toks = tokenize_code("parseHTTPRequest_v2::runTask", 2);
        assert_eq!(toks, vec!["parse", "http", "request", "v2", "run", "task"]);
    }

    #[test]
    fn bm25_ranks_exact_and_rare_matches_first() -> Result<()> {
        let mut engine = Bm25Engine::new(Bm25Config::default())?;
        engine.upsert_document("a.rs", "fn compute_pagerank(graph: &Graph) { pagerank score }")?;
        engine.upsert_document("b.rs", "fn compute_hash(bytes: &[u8]) { hash }")?;
        engine.upsert_document("c.rs", "fn main() { compute_pagerank(); hash(); }")?;

        let hits = engine.search("computePagerank", 3);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].doc_id, "a.rs");
        assert!(hits[0].score > hits.last().map_or(0.0, |h| h.score));
        Ok(())
    }

    #[test]
    fn remove_and_roundtrip_json_keep_counts_consistent() -> Result<()> {
        let mut engine = Bm25Engine::new(Bm25Config::default())?;
        engine.upsert_document("one.rs", "rope buffer chunk")?;
        engine.upsert_document("two.rs", "rope sumtree btree")?;
        assert_eq!(engine.doc_count(), 2);

        assert!(engine.remove_document("one.rs"));
        assert!(!engine.remove_document("missing.rs"));
        assert_eq!(engine.doc_count(), 1);
        assert!(engine.search("chunk", 5).is_empty());

        let json = engine.to_json()?;
        let restored = Bm25Engine::from_json(&json)?;
        assert_eq!(restored.doc_count(), 1);
        assert_eq!(restored.search("sumtree", 1)[0].doc_id, "two.rs");
        Ok(())
    }
}
