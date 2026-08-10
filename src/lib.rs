use zed_extension_api::{
    self as zed, serde_json, Command, ContextServerConfiguration, ContextServerId, Project, Result,
};

struct LocalKeepAiExtension;

impl zed::Extension for LocalKeepAiExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Command> {
        // `lk` is resolved against the user's shell environment by Zed when it
        // spawns the command. Custom install locations are covered by Zed's
        // built-in `context_servers.<id>.command` setting, so the extension
        // carries no path configuration of its own.
        //
        // zed_extension_api 0.7.0 gives this hook a `Project` (worktree ids
        // only) and no worktree resolver, so `Worktree::which` cannot be used
        // here to pre-verify the binary; installation guidance is surfaced via
        // `context_server_configuration` below instead.
        Ok(Command {
            command: "lk".to_string(),
            args: vec!["mcp".to_string()],
            env: vec![],
        })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let installation_instructions =
            include_str!("../configuration/installation_instructions.md").to_string();
        let settings_schema =
            serde_json::json!({"type": "object", "properties": {}}).to_string();

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            default_settings: "{}".to_string(),
            settings_schema,
        }))
    }
}

zed::register_extension!(LocalKeepAiExtension);
