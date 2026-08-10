<p align="center">
  <img src="https://raw.githubusercontent.com/laynef/localkeep-cursor/main/media/lk-logo.png" width="96" alt="Local Keep AI" />
</p>

# Local Keep AI — Zed Extension

Local-first AI coding assistant for Zed. Written in Rust/WASM — the only architecture Zed supports.

## Install

Search **"Local Keep AI"** in Zed Extensions (`Cmd+Shift+X`).

Or add to `~/.config/zed/settings.json`:
```json
{ "extensions": ["local-keep-ai"] }
```

## Build from source

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32-wasip1

# Build
cd ai-platform/integrations/zed
cargo build --target wasm32-wasip1 --release
```

## Requires

```bash
pip install local-keep-ai-cli && sage login
```

## Slash Commands

| Command | Description |
|---|---|
| `/sage <question>` | Ask Local Keep AI anything |
| `/lk-explain [file]` | Explain code |
| `/sage-refactor` | Refactor selection |
| `/sage-tests [file]` | Generate unit tests |
| `/sage-run <task>` | Run agentic task |
| `/sage-commit` | Generate commit message |
| `/sage-models` | List/switch models |
