# ccr

**A Vibe Coded TUI for resuming your other vibe coding sessions.**

You know the drill. You had a great conversation with Claude. You were *in the zone*. Then you closed the terminal. Now it's gone. Lost to the void of `~/.claude/projects/`, buried under a pile of JSONL files with UUID names that mean nothing to anyone.

`ccr` fixes this. Fuzzy-find your old Claude Code conversations and jump right back in. It's like `fzf` for your AI-assisted existential crises.

> Yes, this was vibe coded. No, we are not sorry.

![Rust](https://img.shields.io/badge/rust-edition_2024-orange)
![Vibe](https://img.shields.io/badge/vibe-coded-hotpink)
![Works](https://img.shields.io/badge/works-on_my_machine-green)

## What It Does

1. You type `ccr`
2. A beautiful TUI appears
3. You start typing what you vaguely remember talking about
4. Fuzzy search finds the conversation
5. You hit Enter
6. You're back in the session like you never left

That's it. That's the app.

## Install

```bash
# You need Rust. If you don't have Rust, you have bigger problems.
make install
```

This puts `ccr` in `~/.cargo/bin/`. Make sure that's on your `PATH`, but you probably already know that because you're the kind of person who vibe codes Rust TUIs.

## Usage

### The Simple Way

```bash
eval "$(ccr)"
```

This launches the fuzzy finder, you pick a session, and it `cd`s to the project directory and resumes the Claude conversation. One command. Zero friction.

### Shell Integration (recommended)

Add this to your shell config so you don't have to remember the `eval` wrapper:

**Fish** (`~/.config/fish/config.fish`):
```fish
function ccr-resume
    set cmd (ccr)
    and eval $cmd
end
```

**Bash/Zsh** (`~/.bashrc` or `~/.zshrc`):
```bash
ccr-resume() {
    local cmd
    cmd=$(ccr) && eval "$cmd"
}
```

### Daemon Mode (for the impatient)

`ccr` works fine without a daemon — it just parses your JSONL files on the fly. But if you have *a lot* of conversations (no judgment), you can run the daemon for faster startup:

```bash
# Start the daemon (watches for new conversations in the background)
ccr daemon

# Stop it
ccr daemon --stop
```

The daemon watches `~/.claude/projects/` for changes, keeps an index in memory, and serves it over a Unix socket. If the daemon isn't running, `ccr` falls back to direct parsing. It just works.

## Keybindings

| Key | What It Does |
|-----|-------------|
| Type stuff | Fuzzy search |
| `↑` / `↓` | Navigate results |
| `Ctrl+N` / `Ctrl+P` | Also navigate results (for the vim-brained) |
| `Ctrl+D` / `Ctrl+U` | Scroll the preview pane |
| `Enter` | Resume that session |
| `Escape` | Nevermind, forget it |

## How It Works

```
~/.claude/projects/**/*.jsonl
            ↓
    [ JSONL Parser ] ← or daemon cache
            ↓
    [ Fuzzy Index (nucleo) ]
            ↓
    [ ratatui TUI ]
            ↓
    cd /your/project && claude --resume <session-id>
```

The TUI has three panes:
- **Search input** at the top — type your query
- **Results list** on the left — conversations ranked by fuzzy match score, grouped with project names and relative timestamps
- **Preview pane** on the right — see the full message context before committing

## Built With

- **Rust** — because if you're going to vibe code, at least let the compiler catch your mistakes
- **ratatui** — TUI framework that makes terminal apps look unreasonably good
- **nucleo** — the fuzzy matcher behind Sublime Text, because we have taste
- **tokio** — async runtime for the daemon (it watches files, very impressive)
- **crossterm** — terminal manipulation for people who think raw mode is a lifestyle

## Development

```bash
make build     # Build release
make test      # Run tests (yes, there are tests, we're vibe coded not reckless)
make clippy    # Lint (clean, thank you very much)
make check     # Both of the above
make clean     # Start over, emotionally
```

## FAQ

**Q: Is this production ready?**
A: It's a TUI that reads local files. The blast radius is your terminal. So yes.

**Q: Why Rust?**
A: Have you tried vibe coding in C? The vibes are terrible.

**Q: Why not just `grep` through the JSONL files?**
A: You could. But then you wouldn't have a three-pane TUI with fuzzy matching, syntax highlighting, relative timestamps, and a daemon mode. And honestly, what's the point of anything without a daemon mode?

**Q: Does this work on Linux?**
A: Probably. The Unix socket path adapts based on `$XDG_RUNTIME_DIR`. We thought about that. Vibes can be thoughtful.

**Q: Does this work on Windows?**
A: Let's not ruin the vibes.

## License

Do whatever you want with it. It was vibe coded in an hour.
