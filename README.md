<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="assets/readme/hero-still.webp">
    <img src="assets/readme/hero.webp" width="100%" alt="starfall at work: asked by voice, it opens Gmail, reads an email about Friday dinner, writes to Jonas with the new time, asks before sending and sends it after a yes.">
  </picture>
</p>

<h1 align="center">starfall</h1>

<p align="center">
  <strong>The open source alternative to OpenAI’s Skydive.</strong><br>
  It operates the apps on your computer by voice, with the AI plan you already have.
</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#control">Control</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="ARCHITECTURE.md">Architecture</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache_2.0-2f6bff?style=flat-square" alt="License: Apache 2.0"></a>
  <img src="https://img.shields.io/badge/Windows-11-2f6bff?style=flat-square" alt="Windows 11">
  <img src="https://img.shields.io/badge/macOS-13_or_later-2f6bff?style=flat-square" alt="macOS 13 or later">
  <img src="https://img.shields.io/badge/Built_with-Rust-2f6bff?style=flat-square" alt="Built with Rust">
</p>

## Overview

Tell starfall what you want done. It opens the right app, works in it with your real pointer and keyboard, and tells you the result. You can watch every step and take over at any moment.

It needs no integration with the apps it uses. If an app describes its controls to the system, as screen readers require, starfall can work in it.

**Your choice of AI.** Use your Claude plan through Claude Code, your ChatGPT plan through Codex, an API key, or a model on your own computer.

**Words before pictures.** Your AI receives the names and states of the controls in a window, as text. It asks for a picture only when words are not enough, and you can turn pictures off.

**Your voice stays with you.** Speech is recognized on your computer.

**You decide.** starfall asks before it pays, and before it sends or deletes anything you did not ask it to.

## How it works

1. **You ask.** Press <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>Space</kbd> on Windows, or <kbd>Control</kbd> <kbd>Shift</kbd> <kbd>Space</kbd> on a Mac, then speak or type.
2. **starfall reads the window.** It takes the controls from the system: what each one is called, and whether it is on, off or filled in.
3. **Your AI answers with actions.** Each one runs as soon as its line is complete, so work begins before the answer ends.
4. **Only the changes go back.** Your AI learns what is new, changed or gone, not the whole window again.
5. **The result is checked.** A job cannot be reported as done while something it expected has not happened.

Simple requests such as “scroll down” or “click Save, then press Enter” run at once, without asking any AI.

While it works, you can speak again to correct it, add to the job or stop it. The details are in [ARCHITECTURE.md](ARCHITECTURE.md).

## Get started

starfall is at version 0.1.0 and has no published release yet, so for now you build it from source. Downloads for Windows and Mac will appear on the [releases page](https://github.com/isonlycoolie/starfall/releases).

### Windows 11

You need [Rust](https://rustup.rs) and [Zig](https://ziglang.org/download/). Visual Studio is not required.

```powershell
git clone https://github.com/isonlycoolie/starfall
cd starfall
rustup toolchain install 1.99.1-x86_64-pc-windows-gnu
scripts\build.ps1
scripts\voice.ps1
target\release\starfall.exe
```

`voice.ps1` downloads the speech model once, about half a gigabyte, and verifies every file. Leave it out if you only want to type.

### Mac with Apple silicon

You need macOS 13 or later, Rust 1.95 or later and the Xcode command line tools.

```bash
git clone https://github.com/isonlycoolie/starfall
cd starfall
bash scripts/package.sh
open target/package/starfall.app
```

On first start, allow Accessibility when macOS asks. starfall needs it to read and use your apps. Microphone and Screen Recording are optional.

### Connect your AI

Choose one in Settings:

- **Claude.** Install Claude Code and sign in to it once.
- **ChatGPT.** Install Codex and sign in to it once.
- **Your own key.** OpenAI, Anthropic, Google Gemini, OpenRouter, Groq, DeepSeek, Mistral, xAI, or any address that speaks the OpenAI format.
- **On your computer.** Ollama or LM Studio. No key is needed.

starfall never sees your Claude or ChatGPT login. Your provider’s own limits and prices apply.

### From the command line

The same build includes a command line version:

```powershell
target\release\starfall-cli.exe go "what version of Windows is this"
```

`starfall-cli state "window title"` prints what your AI would be told about a window.

