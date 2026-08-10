use schemars::JsonSchema;
use serde::Deserialize;
use zed::settings::ContextServerSettings;
use zed_extension_api::{
    self as zed, serde_json, Command, ContextServerConfiguration, ContextServerId, Project, Result,
};

/// Settings are optional: with none configured, the extension launches `lk mcp`
/// and lets Zed's shell environment resolve `lk` from PATH. `path` overrides
/// the binary location for installs outside PATH (pyenv, custom venvs).
#[derive(Debug, Default, Deserialize, JsonSchema)]
struct LocalKeepAiSettings {
    /// Path to the Local Keep AI CLI binary (defaults to `lk` on PATH).
    path: Option<String>,
}

struct LocalKeepAiExtension;

impl zed::Extension for LocalKeepAiExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let settings = ContextServerSettings::for_project("mcp-server-local-keep-ai", project)
            .ok()
            .and_then(|settings| settings.settings)
            .and_then(|value| serde_json::from_value::<LocalKeepAiSettings>(value).ok())
            .unwrap_or_default();

        Ok(Command {
            command: settings.path.unwrap_or_else(|| "lk".to_string()),
            args: vec!["mcp".to_string()],
            env: vec![("NO_COLOR".to_string(), "1".to_string())],
        })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let installation_instructions =
            include_str!("../configuration/installation_instructions.md").to_string();
        let default_settings = include_str!("../configuration/default_settings.jsonc").to_string();
        let settings_schema = serde_json::to_string(&schemars::schema_for!(LocalKeepAiSettings))
            .map_err(|e| e.to_string())?;

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            default_settings,
            settings_schema,
        }))
    }
}

zed::register_extension!(LocalKeepAiExtension);
