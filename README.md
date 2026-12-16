# starfall

Gives the AI you already pay for a pointer and a keyboard.

starfall reads the controls of any Windows program as states (what is on, off, new and changed), gives them to your AI as a few words, and carries out what it answers with your real pointer. No screenshots are taken.

## Build

Windows 11, with Rust and Zig. Visual Studio is not needed.

```powershell
rustup toolchain install 1.99.1-x86_64-pc-windows-gnu
scripts\build.ps1
```

## Use

Sign in to Claude Code or Codex once, then:

```
starfall-cli go "what version of Windows is this"
```

Touch the mouse and it waits for you. Press Esc and it stops.
