# Local Keep AI

Local-first AI coding assistant — 1,000+ free models, no API key needed for local models.

1. Install the CLI:

   ```sh
   pip install local-keep-ai-cli
   ```

2. Sign in (free account):

   ```sh
   lk login
   ```

The context server runs `lk mcp`, exposing Local Keep AI tools (ask, model listing) to the Agent Panel. If `lk` lives somewhere Zed's environment does not reach, point the server at it in your Zed `settings.json`:

```json
{
  "context_servers": {
    "mcp-server-local-keep-ai": {
      "command": {
        "path": "/absolute/path/to/lk",
        "arguments": ["mcp"]
      }
    }
  }
}
```
