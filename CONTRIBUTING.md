# Contributing to starfall

Thank you for helping. This guide takes you from an idea to a merged change.

## Before you start

- **A bug:** [open an issue](https://github.com/isonlycoolie/starfall/issues/new/choose) and say what you asked, what happened and what you expected.
- **A small fix:** send a pull request directly.
- **A new feature or a larger change:** open an issue first, so we can agree on the approach before you spend time on it.
- **A security problem:** do not open an issue. Follow [SECURITY.md](SECURITY.md).

Reading [ARCHITECTURE.md](ARCHITECTURE.md) first will save you time.

## Set up

Follow [Get started](README.md#get-started) to build starfall once. Then check that the tests pass.

On Windows:

```powershell
scripts\build.ps1 "test --lib"
```

On a Mac:

```bash
cargo test --lib
```

## Try it safely

starfall moves the real pointer and types on the real keyboard. When you try a change:

- Use throwaway documents and test accounts.
- Save your work and close anything private first. Some apps restore old documents when they open.
- Press `Esc` to stop it at any time.

`scripts/try` drives real programs with a pretend AI, so it needs no plan and no key. `starfall-cli go -v "your job"` shows every turn and everything the AI was told.

## What a good change looks like

- **It works for a kind of control, not for one app.** No app is named in the engine.
- **It respects the systems' boundary.** Code that depends on Windows or macOS belongs in `src/machine`. If you change a name there, change it for both.
- **It saves turns.** An extra question to the AI costs a second or more.
- **It keeps the person in charge.** A change must never weaken stopping, waiting or asking for consent.
- **It is small.** One change for each pull request, with no unrelated edits.
- **It is tested.** Logic that can be tested without a window has a unit test beside it.

Format the code with `cargo fmt` before you commit.

## Branches

- **`main`** is what people download. Only `dev` is merged into it, by a maintainer, when a version is ready.
- **`dev`** is where finished work comes together. Every pull request goes here.
- **Your branch** starts from `dev`, in your fork, and holds one change. Name it after the work, such as `feat/read-tables` or `fix/lost-focus`.

```bash
git clone https://github.com/YOUR-NAME/starfall
cd starfall
git remote add upstream https://github.com/isonlycoolie/starfall
git fetch upstream
git switch -c fix/lost-focus upstream/dev
```

Nobody pushes to `main` or `dev` directly. A change goes in after its checks pass and a maintainer has approved it.

## Limits

They keep reviews quick and the people who use starfall safe.

- One change for each pull request, and about 400 changed lines at most. Split larger work, or agree on it in an issue first.
- No more than three open pull requests for each person at a time.
- **Open an issue before** you add a dependency, contact a new address on the internet, ask the system for another permission, or change how consent, stopping, passwords or keys work.
- The workflows that build and publish starfall are changed by maintainers only.
- No programs, libraries or other binary files, no keys, and no screenshots with private information.

Checks on a first contribution start after a maintainer has looked at it. They run without access to any key.

## Commits

Write short, scoped messages that say what changed:

```
feat(crew): press only what has one meaning
fix(feed): keep ids when a list reloads
docs: explain the voice download
```

Use `feat`, `fix`, `perf`, `test`, `docs`, `build`, `ci` or `chore`, and the folder under `src` as the scope. Keep the message to eight words and a commit to about 100 added lines.

## Pull requests

1. Fork the repository and create a branch from `dev`.
2. Make the change and run the tests.
3. Open the pull request against `dev` and fill in the template. Say on which system you tried it and in which apps.
4. Answer the review. A maintainer merges it when it is ready.

You may use AI tools to write code. You are responsible for the result: understand it, test it and be able to explain it.

## License of contributions

By submitting a contribution you agree that it is provided under the [Apache License 2.0](LICENSE), as section 5 of that license describes. Submit only work that you have the right to share.
