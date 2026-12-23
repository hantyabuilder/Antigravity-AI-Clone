//! Shell integration script emitter injecting OSC 133 command block markers across shells.

use std::path::Path;

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Supported interactive shell families for automatic OSC 133 hook injection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShellKind {
    Bash,
    Zsh,
    Fish,
    PowerShell,
}

/// Generated hook snippet and environment guard preventing double initialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrationBundle {
    pub shell: ShellKind,
    pub guard_env_var: String,
    pub script: String,
}

/// Emits non-invasive OSC 133 integration hooks for Bash, Zsh, Fish, and PowerShell.
#[derive(Debug, Default, Clone, Copy)]
pub struct ShellIntegrationEngine;

impl ShellIntegrationEngine {
    /// Creates a new [`ShellIntegrationEngine`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Infers the [`ShellKind`] from a shell binary path such as `/bin/zsh` or `pwsh.exe`.
    #[must_use]
    pub fn detect_shell(&self, executable: &Path) -> Option<ShellKind> {
        let name = executable.file_stem()?.to_str()?.to_lowercase();
        match name.as_str() {
            "bash" | "sh" => Some(ShellKind::Bash),
            "zsh" => Some(ShellKind::Zsh),
            "fish" => Some(ShellKind::Fish),
            "pwsh" | "powershell" => Some(ShellKind::PowerShell),
            _ => None,
        }
    }

    /// Produces the OSC 133 integration script bundle for the requested shell family.
    #[must_use]
    pub fn generate_bundle(&self, shell: ShellKind) -> IntegrationBundle {
        let script = match shell {
            ShellKind::Bash => BASH_OSC133_SCRIPT,
            ShellKind::Zsh => ZSH_OSC133_SCRIPT,
            ShellKind::Fish => FISH_OSC133_SCRIPT,
            ShellKind::PowerShell => PWSH_OSC133_SCRIPT,
        };
        debug!(target: "terminal_pty", ?shell, "generated OSC 133 shell integration bundle");
        IntegrationBundle {
            shell,
            guard_env_var: "ANTIGRAVITY_SHELL_INTEGRATION".to_owned(),
            script: script.to_owned(),
        }
    }
}

const BASH_OSC133_SCRIPT: &str = r#"if [ -z "${ANTIGRAVITY_SHELL_INTEGRATION:-}" ]; then
  export ANTIGRAVITY_SHELL_INTEGRATION=1
  __ag_precmd() {
    local code=$?
    printf '\033]133;D;%d\007\033]133;A\007' "$code"
  }
  __ag_preexec() {
    printf '\033]133;C\007'
  }
  PROMPT_COMMAND="__ag_precmd${PROMPT_COMMAND:+;$PROMPT_COMMAND}"
  trap '__ag_preexec' DEBUG
fi
"#;

const ZSH_OSC133_SCRIPT: &str = r#"if [[ -z "${ANTIGRAVITY_SHELL_INTEGRATION:-}" ]]; then
  export ANTIGRAVITY_SHELL_INTEGRATION=1
  __ag_precmd() {
    local code=$?
    print -Pn "\e]133;D;${code}\a\e]133;A\a"
  }
  __ag_preexec() {
    print -Pn "\e]133;C\a"
  }
  precmd_functions+=(__ag_precmd)
  preexec_functions+=(__ag_preexec)
fi
"#;

const FISH_OSC133_SCRIPT: &str = r#"if not set -q ANTIGRAVITY_SHELL_INTEGRATION
  set -gx ANTIGRAVITY_SHELL_INTEGRATION 1
  function __ag_prompt --on-event fish_prompt
    set -l code $status
    printf '\e]133;D;%d\a\e]133;A\a' $code
  end
  function __ag_preexec --on-event fish_preexec
    printf '\e]133;C\a'
  end
end
"#;

const PWSH_OSC133_SCRIPT: &str = r#"if (-not $env:ANTIGRAVITY_SHELL_INTEGRATION) {
  $env:ANTIGRAVITY_SHELL_INTEGRATION = "1"
  $global:__ag_orig_prompt = $function:prompt
  function global:prompt {
    $code = if ($?) { 0 } else { 1 }
    Write-Host -NoNewline "`e]133;D;$code`a`e]133;A`a"
    & $global:__ag_orig_prompt
  }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_all_supported_shells_and_emits_osc133_markers() {
        let engine = ShellIntegrationEngine::new();
        assert_eq!(engine.detect_shell(Path::new("/bin/bash")), Some(ShellKind::Bash));
        assert_eq!(engine.detect_shell(Path::new("/opt/homebrew/bin/zsh")), Some(ShellKind::Zsh));
        assert_eq!(engine.detect_shell(Path::new("/usr/bin/fish")), Some(ShellKind::Fish));
        assert_eq!(
            engine.detect_shell(Path::new("C:/Program Files/PowerShell/7/pwsh.exe")),
            Some(ShellKind::PowerShell)
        );
        assert_eq!(engine.detect_shell(Path::new("/bin/unknown")), None);

        for kind in [
            ShellKind::Bash,
            ShellKind::Zsh,
            ShellKind::Fish,
            ShellKind::PowerShell,
        ] {
            let bundle = engine.generate_bundle(kind);
            assert!(bundle.script.contains("133;A"));
            assert!(bundle.script.contains("133;D"));
            assert!(bundle.script.contains(&bundle.guard_env_var));
        }
    }
}
