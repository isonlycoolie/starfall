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

