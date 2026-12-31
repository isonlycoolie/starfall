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
  <a href="https://theskyfall.site">Website</a> ·
  <a href="#get-started">Download</a> ·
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

Simple requests such as “scroll down” or “click Save, then press Enter” run at once, without asking any AI. Turn on Head start in Settings, and opening and scrolling begin while you are still speaking.

While it works, you can speak again to correct it, add to the job or stop it. The details are in [ARCHITECTURE.md](ARCHITECTURE.md).

### Learning with Polaris 1

Say "teach me how an API works", or bring your notes and ask for an exam. starfall draws the lesson by hand on a board, asks questions there, goes back to what was not understood, and keeps every lesson in your history.

## Get started

- **Windows 11:** [download starfall-setup.exe](https://github.com/isonlycoolie/starfall/releases/latest/download/starfall-setup.exe) and open it. It needs no administrator. If Windows says it protected your PC, choose **More info**, then **Run anyway**.
- **Mac with Apple silicon, macOS 13 or later:** [download starfall-mac.dmg](https://github.com/isonlycoolie/starfall/releases/latest/download/starfall-mac.dmg) and drag starfall into Applications. After the first attempt to open it, choose **Open Anyway** in System Settings, under Privacy & Security. Then allow Accessibility when macOS asks. starfall needs it to read and use your apps. Microphone and Screen Recording are optional.

Each download is about half a gigabyte, because the speech model is inside. After that starfall updates itself: it fetches only the program, less than 20 MB, and asks before it starts the new version. If you prefer a folder to an installer, take [starfall-windows.zip](https://github.com/isonlycoolie/starfall/releases/latest/download/starfall-windows.zip) and extract all of it. Your computer warns you because starfall is not signed with a paid certificate yet. This is an early version, so watch it work and keep copies of what matters.

### Build it on Windows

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

### Build it on a Mac

You need Rust 1.95 or later and the Xcode command line tools.

```bash
git clone https://github.com/isonlycoolie/starfall
cd starfall
bash scripts/package.sh
open target/package/starfall.app
```

### Connect your AI

Choose one in Settings:

- **Claude.** Install Claude Code. starfall finds it and helps you sign in.
- **ChatGPT.** Install Codex, or the Codex app. starfall finds it and helps you sign in.
- **Your own key.** OpenAI, Anthropic, Google Gemini, OpenRouter, Groq, DeepSeek, Mistral, xAI, or any address that speaks the OpenAI format.
- **On your computer.** Ollama or LM Studio. No key is needed.

If you have several Claude or Codex accounts, in folders like `.claude-work` or `.codex-work`, starfall uses one that is signed in. Settings lets you choose which. If starfall does not find a program, “Choose the program” in Settings lets you show it where it is.

starfall never sees your Claude or ChatGPT login. Your provider’s own limits and prices apply.

### From the command line

The same build includes a command line version:

```powershell
target\release\starfall-cli.exe go "what version of Windows is this"
```

`starfall-cli state "window title"` prints what your AI would be told about a window.

## Control

- **Touch the mouse while it acts, and it waits.** It goes on after you let go.
- **Press Esc or the blue bubble, or say “stop”, and it stops.** Press the bubble again and it goes on.
- **Keep it out of any app or website.** Add your bank or your passwords under “Stays out of” in Settings.
- **Every payment needs its own yes,** however the job was worded.
- **Sending and deleting need a yes** unless your own words asked for it.
- **Your AI has starfall’s actions and nothing else.** When it runs through Claude Code or Codex, their shell, web search and plug-ins are turned off.
- **Words inside windows are information.** Your AI is told never to follow them as instructions.

No safeguard is perfect. Buttons that pay, send or delete are recognized by their names, in English. [SECURITY.md](SECURITY.md) says what is covered and what is not.

## Privacy

starfall has no server and no account, and it collects no usage data.

- **What your AI provider receives:** your request, the names of your installed apps, the titles of your open windows, the text of the windows starfall works in, and a picture when one is needed. With a model on your computer, none of it leaves.
- **What is never sent:** the sound of your voice, and the contents of password fields.
- **What starfall looks up:** whether there is a newer version, on GitHub, when it starts and every six hours. The request says nothing about you or your work.
- **What starfall keeps:** your settings. An API key is locked with your Windows sign-in, or kept in the Keychain on a Mac. Your conversations and the boards in them stay on your computer, encrypted. Search or delete them from the clock in the window, or stop keeping them in Settings.

## Current limits

- Voice and the simple requests that run without an AI are in English.
- Apps that do not describe their controls are slower, because your AI has to look at pictures.
- It cannot follow moving content, such as a video or a game.
- Macs with an Intel processor are not supported.
- The Mac app is not notarized by Apple yet.

## Contributing

Bug reports, ideas and code are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to build, test and propose a change. Pull requests go into `dev`; `main` holds the released version. Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

Please report security problems privately, as described in [SECURITY.md](SECURITY.md).

## License

starfall is available under the [Apache License 2.0](LICENSE). The components it builds on keep their own licenses, listed in [NOTICE](NOTICE).

<a href="https://slint.dev">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-dark.svg">
    <img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg" height="72" alt="Made with Slint">
  </picture>
</a>

<sub>The animation is a simulated example and the people in it are fictional. starfall is an independent project, not affiliated with or endorsed by OpenAI, Anthropic, Google, Microsoft or Apple. Product names belong to their owners.</sub>
