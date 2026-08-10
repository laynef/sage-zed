use zed_extension_api::{
    self as zed, SlashCommand, SlashCommandArgumentCompletion, SlashCommandOutput,
    SlashCommandOutputSection, Worktree,
};

struct SageExtension;

const SAGE_CANDIDATES: &[&str] = &[
    "lk",
    // `lk` is THE Local Keep AI command; `sage` stays as the CLI's own
    // compatibility alias for older installs.
    "~/.local/bin/lk",
    "~/.pyenv/shims/lk",
    "/opt/homebrew/bin/lk",
    "/usr/local/bin/lk",
    "~/.local/bin/sage",
    "~/.pyenv/shims/sage",
    "/opt/homebrew/bin/sage",
    "/usr/local/bin/sage",
];

impl SageExtension {
    fn find_sage(&self) -> Option<String> {
        // Try each candidate path
        for candidate in SAGE_CANDIDATES {
            let expanded = if candidate.starts_with("~/") {
                let home = std::env::var("HOME").unwrap_or_default();
                format!("{}{}", home, &candidate[1..])
            } else {
                candidate.to_string()
            };
            if std::path::Path::new(&expanded).exists() {
                return Some(expanded);
            }
        }
        // Try which/where
        if let Ok(output) = std::process::Command::new("which").arg("lk").output() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() && std::path::Path::new(&path).exists() {
                return Some(path);
            }
        }
        None
    }

    fn run_sage(&self, args: &[&str], cwd: Option<&str>) -> Result<String, String> {
        let binary = self.find_sage().ok_or_else(|| {
            "lk not found. Install: pip install local-keep-ai-cli && lk login".to_string()
        })?;

        let mut cmd = std::process::Command::new(&binary);
        cmd.args(args);
        cmd.env("NO_COLOR", "1");
        cmd.env("TERM", "dumb");
        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }

        let output = cmd.output().map_err(|e| format!("Failed to run sage: {}", e))?;
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    fn read_default_model(&self) -> String {
        let home = std::env::var("HOME").unwrap_or_default();
        let config_path = format!("{}/.sage/config.json", home);
        if let Ok(content) = std::fs::read_to_string(&config_path) {
            // Simple JSON extraction — find "default_model":"value"
            if let Some(start) = content.find("\"default_model\"") {
                if let Some(colon) = content[start..].find(':') {
                    let rest = &content[start + colon + 1..].trim_start();
                    if rest.starts_with('"') {
                        if let Some(end) = rest[1..].find('"') {
                            return rest[1..end + 1].to_string();
                        }
                    }
                }
            }
        }
        "cloud:qwen3-coder".to_string()
    }
}

impl zed::Extension for SageExtension {
    fn new() -> Self {
        SageExtension
    }

    fn complete_slash_command_argument(
        &self,
        command: SlashCommand,
        _args: Vec<String>,
    ) -> Result<Vec<SlashCommandArgumentCompletion>, String> {
        if command.name == "lk-models" {
            // Offer model completions by running sage models
            if let Ok(output) = self.run_sage(&["models", "--all"], None) {
                let models: Vec<SlashCommandArgumentCompletion> = output
                    .lines()
                    .filter(|l| {
                        l.contains("cloud:")
                            || l.contains("openrouter:")
                            || l.contains("ollama:")
                    })
                    .filter_map(|l| l.trim().split_whitespace().next().map(String::from))
                    .map(|m| SlashCommandArgumentCompletion {
                        label: m.clone(),
                        new_text: m,
                        run_command: true,
                    })
                    .collect();
                return Ok(models);
            }
        }
        Ok(vec![])
    }

    fn run_slash_command(
        &self,
        command: SlashCommand,
        args: Vec<String>,
        worktree: Option<&Worktree>,
    ) -> Result<SlashCommandOutput, String> {
        let model = self.read_default_model();
        let cwd = worktree.map(|w| w.root_path()).as_deref().map(|s| s.to_string());
        let cwd_ref = cwd.as_deref();

        let (text, label) = match command.name.as_str() {
            "lk" => {
                let question = args.join(" ");
                if question.is_empty() {
                    return Err("Usage: /sage <question>".to_string());
                }
                let out = self.run_sage(&["ask", "--model", &model, "--raw", &question], cwd_ref)?;
                (out, format!("sage: {}", &question[..question.len().min(50)]))
            }

            "lk-explain" => {
                let file = args.get(0).cloned().unwrap_or_default();
                let out = if !file.is_empty() {
                    self.run_sage(&["ask", "--model", &model, "--file", &file, "Explain this code."], cwd_ref)?
                } else {
                    self.run_sage(&["ask", "--model", &model, "--raw", "Explain the selected code."], cwd_ref)?
                };
                (out, "sage: explain".to_string())
            }

            "lk-refactor" => {
                let task = args.join(" ");
                let prompt = if task.is_empty() {
                    "Refactor this code for clarity and best practices.".to_string()
                } else {
                    format!("Refactor: {}", task)
                };
                let out = self.run_sage(&["ask", "--model", &model, "--raw", &prompt], cwd_ref)?;
                (out, "sage: refactor".to_string())
            }

            "lk-tests" => {
                let file = args.get(0).cloned().unwrap_or_default();
                let out = if !file.is_empty() {
                    self.run_sage(
                        &["ask", "--model", &model, "--file", &file,
                          "Generate comprehensive unit tests covering happy paths, edge cases, and errors."],
                        cwd_ref,
                    )?
                } else {
                    self.run_sage(
                        &["ask", "--model", &model, "--raw",
                          "Generate tests for the current file."],
                        cwd_ref,
                    )?
                };
                (out, "sage: generate tests".to_string())
            }

            "lk-run" => {
                let task = args.join(" ");
                if task.is_empty() {
                    return Err("Usage: /lk-run <task description>".to_string());
                }
                let out = self.run_sage(
                    &["run", "--model", &model, "--quiet", "--prompt", &task],
                    cwd_ref,
                )?;
                (out, format!("sage run: {}", &task[..task.len().min(50)]))
            }

            "lk-commit" => {
                let diff_output = std::process::Command::new("git")
                    .args(&["diff", "--staged"])
                    .current_dir(cwd_ref.unwrap_or("."))
                    .output()
                    .map_err(|e| format!("git diff failed: {}", e))?;

                let diff = String::from_utf8_lossy(&diff_output.stdout).to_string();
                if diff.trim().is_empty() {
                    return Err("No staged changes. Run: git add <files>".to_string());
                }

                let prompt = format!(
                    "Write a git commit message (conventional commits format) for:\n\n{}",
                    &diff[..diff.len().min(3000)]
                );
                let out = self.run_sage(&["ask", "--model", &model, "--raw", &prompt], cwd_ref)?;
                (out, "sage: commit message".to_string())
            }

            "lk-models" => {
                let out = self.run_sage(&["models", "--all"], cwd_ref)?;
                let current = self.read_default_model();
                (
                    format!("Current model: {}\n\n{}", current, out),
                    "sage: models".to_string(),
                )
            }

            _ => return Err(format!("Unknown command: {}", command.name)),
        };

        Ok(SlashCommandOutput {
            sections: vec![SlashCommandOutputSection {
                range: (0..text.len()).into(),
                label,
            }],
            text,
        })
    }
}

zed::register_extension!(SageExtension);
