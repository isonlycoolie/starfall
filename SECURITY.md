# Security

starfall can use a computer the way its owner can, so we take security reports seriously.

## Report a problem

Please do not describe a security problem in a public issue.

[Report it privately on GitHub](https://github.com/isonlycoolie/starfall/security/advisories/new). Only the maintainers can read it. Include:

- what someone could do with it
- the steps to reproduce it
- the version or commit, and the operating system

We will confirm that we received it, keep you informed while we work on it, and credit you when the fix is published, unless you prefer otherwise. Please give us a reasonable time to fix the problem before you write about it.

## Supported versions

starfall has not reached version 1.0. Fixes are made in the newest version only.

## What we most want to know about

- A way to pay, send or delete without the consent described below
- Text in a window, web page, email or picture that makes starfall act against its owner's wishes
- Reading the contents of password fields
- Access to a stored API key
- `Esc`, “stop” or touching the mouse failing to interrupt the work

## How starfall protects its owner

- **Consent is checked in code.** Immediately before a press, starfall looks at the name of the button. Agents cannot spend until the person turns it on. Then a payment needs a yes of its own, unless it is in a place the person added and within the limits set there. Sending and deleting need a yes unless the person's own words asked for it.
- **Working alone gives no extra rights.** An agent that starts by itself may send or delete without a yes only if the person allowed it for that agent. A schedule is set or cancelled without a question only if their own words asked for one. What the AI proposes needs a yes, and every change is named under the answer. Alone, an agent can change no schedule.
- **A job that was cut off is careful.** What it is about to send, delete or pay may be done already, so it asks, whatever it was allowed.
- **The AI is confined.** It receives starfall's actions and nothing else. The tools, plug-ins and web search of Claude Code and Codex are turned off.
- **Passwords are not read.** The contents of password fields are left out of what is read.
- **Keys are protected.** An API key is encrypted for the person's Windows account, or kept in the Mac's Keychain.
- **Conversations are protected.** They are kept on the computer only, encrypted for the person's Windows account, or with a key only that Mac account can read.
- **Updates are signed.** starfall only takes a new version that was signed with the key of its releases, and checks it again before it puts it in place.
- **Downloads are verified.** The files of the speech model and its engine are checked against known checksums.

## Known limits

We would rather state these than let you discover them:

- The consent check recognizes buttons by the beginning of their names, in English. It does not cover buttons in other languages, buttons without a name, or pressing Enter to send a chat message. In those cases only the instruction given to the AI applies.
- The price of a payment is what the AI read in the window. starfall checks that this price is really shown there and counts it, but a window can show a wrong price. Other currencies are counted with rough rates, not those of today.
- Asking before overwriting a file or signing in is an instruction to the AI, not a check in code.
- The AI is told to treat words inside windows as information. No AI follows such an instruction perfectly. Watch the work when the content comes from people you do not trust.
- The names of your installed apps, the titles of your open windows, and the text and pictures of the windows starfall works in are sent to the AI you choose. Use a local model if that is not acceptable.
- A picture shows whatever is visible in the window. You can turn pictures off in Settings.
