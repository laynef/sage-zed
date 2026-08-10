use zed_extension_api::{
    self as zed, Command, ContextServerConfiguration, ContextServerId, Project, Result,
    settings::ContextServerSettings,
};

const INSTALL_HINT: &str =
    "Local Keep AI CLI not found. Install it with `pip install local-keep-ai-cli && lk login`, \
     or set `command.path` for this context server in your Zed settings to the absolute path \
     of the `lk` binary.";

struct LocalKeepAiExtension;

impl zed::Extension for LocalKeepAiExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        // Zed's built-in per-server `command` settings are the user's way to
        // point at a custom `lk` install; honor them fully (path, arguments,
        // env) before falling back to PATH resolution.
        let settings = ContextServerSettings::for_project(context_server_id.as_ref(), project)?;
        if let Some(command) = settings.command {
            let path = command.path.ok_or(INSTALL_HINT)?;
            return Ok(Command {
                command: path,
                args: command.arguments.unwrap_or_else(|| vec!["mcp".to_string()]),
                env: command.env.map(Vec::from_iter).unwrap_or_default(),
            });
        }

        // No override configured: let Zed resolve `lk` from the user's shell
        // environment. (`Worktree::which` is not reachable from this hook —
        // it receives a `Project`, which exposes only worktree ids — so a
        // missing binary surfaces through Zed's spawn error plus the
        // installation instructions below.)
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
            zed::serde_json::json!({"type": "object", "properties": {}}).to_string();

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            default_settings: "{}".to_string(),
            settings_schema,
        }))
    }
}

zed::register_extension!(LocalKeepAiExtension);
