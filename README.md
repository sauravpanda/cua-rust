# CUA - Computer Use Agent in Rust

A CLI tool that uses AI vision to control your computer via natural language commands. Tell it what you want to do, and watch it take control of your mouse and keyboard to complete the task.

https://github.com/user/cua-rust

## Demo

```bash
$ cua --task "open spotify and play some lo-fi music"

--- Step 1 ---
Gemini says: ACTION: click 45 1420
Clicking at 45, 1420
--- Step 2 ---
Gemini says: ACTION: click 512 384
Clicking at 512, 384
--- Step 3 ---
Gemini says: ACTION: type lo-fi music
Typing: lo-fi music
--- Step 4 ---
Gemini says: ACTION: done Spotify is now playing lo-fi music
Task Complete: Spotify is now playing lo-fi music
```

## Features

- **Natural Language Control** - Describe tasks in plain English
- **Vision-Based** - Uses AI to understand what's on screen
- **Multiple Actions** - Click, type, scroll, and more
- **Debug Mode** - Saves screenshots with click markers for debugging
- **Configurable** - Adjust steps, delays, and verbosity
- **Dry Run** - Preview actions without executing them

## Installation

### Prerequisites

- Rust 1.80+ ([install](https://rustup.rs/))
- macOS (Linux/Windows support coming)
- Gemini API key ([get one](https://makersuite.google.com/app/apikey))

### Build from source

```bash
git clone https://github.com/user/cua-rust.git
cd cua-rust
cargo build --release
```

The binary will be at `target/release/cua`.

### Set up API key

Create a `.env` file in the project root:

```bash
echo "GEMINI_API_KEY=your-api-key-here" > .env
```

Or export it directly:

```bash
export GEMINI_API_KEY="your-api-key-here"
```

## macOS Permissions

CUA needs two permissions to work:

### 1. Screen Recording
First run will prompt you. Or manually:
- System Settings → Privacy & Security → Screen Recording
- Enable for your terminal app (Terminal, iTerm2, Warp, etc.)

### 2. Accessibility
- System Settings → Privacy & Security → Accessibility
- Enable for your terminal app

**Note:** You may need to restart your terminal after granting permissions.

## Usage

### Basic usage

```bash
cargo run -- --task "your task here"
```

Or if installed:

```bash
cua --task "your task here"
```

### Examples

```bash
# Click on something
cua --task "click the Apple menu"

# Open an app
cua --task "open Safari"

# Type text
cua --task "open Notes and type 'Hello World'"

# Complex tasks
cua --task "open Spotify, search for 'lofi beats', and play the first playlist"
```

### Options

| Flag | Default | Description |
|------|---------|-------------|
| `--task` | required | The task to perform |
| `--max-steps` | 10 | Maximum number of actions |
| `--delay` | 1000 | Milliseconds between actions |
| `--verbose` | false | Show detailed debug output |
| `--dry-run` | false | Show actions without executing |

### Examples with options

```bash
# Limit to 5 steps
cua --task "open calculator" --max-steps 5

# Slower execution (2 second delays)
cua --task "send an email" --delay 2000

# See what it would do without doing it
cua --task "delete all my files" --dry-run

# Debug mode
cua --task "click Settings" --verbose
```

## How It Works

```
┌─────────────────────────────────────────────────────────────────┐
│                         Agent Loop                               │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  1. Screenshot ──→ 2. Resize/Encode ──→ 3. Send to Gemini       │
│        ↑                                        │                │
│        │                                        ↓                │
│  6. Execute ←── 5. Parse Action ←── 4. Receive Response         │
│        │                                                         │
│        └──────────────── Loop until "done" ─────────────────────│
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

1. **Screenshot** - Captures your screen using `xcap`
2. **Process** - Resizes image and encodes to base64
3. **Send** - Sends to Gemini Vision API with task + history
4. **Receive** - Gets structured action response
5. **Parse** - Converts response to Action enum
6. **Execute** - Performs the action (click, type, scroll)
7. **Repeat** - Until task is complete or max steps reached

## Supported Actions

| Action | Format | Description |
|--------|--------|-------------|
| Click | `ACTION: click X Y` | Click at coordinates |
| Type | `ACTION: type TEXT` | Type text |
| Scroll | `ACTION: scroll up/down AMOUNT` | Scroll the screen |
| Done | `ACTION: done MESSAGE` | Task complete |

## Debug Output

Each run creates a `debug_<timestamp>/` folder with:
- Screenshots from each step
- Red crosshairs showing where clicks occurred

Useful for debugging when clicks miss their target.

## Project Structure

```
cua/
├── Cargo.toml
├── .env                 # API key (don't commit!)
└── src/
    ├── main.rs          # CLI entry point
    ├── agent.rs         # Main agent loop
    ├── screenshot.rs    # Screen capture
    ├── image_processing.rs  # Resize, encode, debug images
    ├── api_client.rs    # Gemini API communication
    ├── actions.rs       # Action enum & parser
    ├── executor.rs      # Mouse/keyboard control
    └── error.rs         # Custom error types
```

## Troubleshooting

### "Permission denied" errors
Make sure you've granted Screen Recording and Accessibility permissions to your terminal.

### Clicks are offset/wrong position
This can happen with Retina displays. The coordinate scaling should handle this automatically, but if issues persist, check the debug screenshots to see where clicks are landing.

### "Missing API key" error
Make sure `GEMINI_API_KEY` is set in your `.env` file or environment.

### Agent gets stuck in a loop
The agent might repeat actions if it doesn't recognize task completion. Use `--max-steps` to limit iterations, or try rephrasing your task.

## Roadmap

- [ ] More actions (right-click, double-click, drag, keyboard shortcuts)
- [ ] Better error handling and retry logic
- [ ] Multi-monitor support
- [ ] Region capture (screenshot part of screen)
- [ ] Multiple LLM support (Claude, GPT-4, local models)
- [ ] Voice input
- [ ] Web API / server mode

See [PROJECT_PLAN.md](PROJECT_PLAN.md) for the full roadmap.

## Contributing

Contributions welcome! This project was built as a Rust learning exercise, so the code might not be idiomatic in places.

1. Fork the repo
2. Create a feature branch
3. Make your changes
4. Run `cargo clippy` and `cargo fmt`
5. Submit a PR

## Built With

- [clap](https://crates.io/crates/clap) - CLI argument parsing
- [xcap](https://crates.io/crates/xcap) - Screen capture
- [enigo](https://crates.io/crates/enigo) - Mouse/keyboard control
- [reqwest](https://crates.io/crates/reqwest) - HTTP client
- [tokio](https://crates.io/crates/tokio) - Async runtime
- [serde](https://crates.io/crates/serde) - Serialization
- [image](https://crates.io/crates/image) - Image processing

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

Inspired by [browser-use](https://github.com/browser-use/browser-use) and Anthropic's computer use demo.

---

**Note:** This tool can control your computer. Use responsibly and don't run tasks like "delete all my files" without `--dry-run` first!
