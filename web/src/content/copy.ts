export const services = [
  { name: "Claude", file: "claude", plain: false },
  { name: "ChatGPT", file: "openai", plain: true },
  { name: "Gemini", file: "gemini", plain: false },
  { name: "OpenRouter", file: "openrouter", plain: true },
  { name: "Mistral", file: "mistral", plain: false },
  { name: "DeepSeek", file: "deepseek", plain: false },
  { name: "Ollama", file: "ollama", plain: true },
  { name: "LM Studio", file: "lmstudio", plain: true },
];

/** What OpenAI says of Skydive, read on 17 December 2026 at openai.com/index/meet-skydive and in its help centre.
    Each side is given in the parts it breaks into on a small screen, so both sides always take the same number of lines. */
export const compared = [
  { what: "Source code", ours: ["Open on GitHub"], theirs: ["Not published"] },
  { what: "AI model", ours: ["Yours,", "cloud or local"], theirs: ["OpenAI’s", "GPT-6 family"] },
  { what: "What the model sees", ours: ["Text, pictures", "if needed"], theirs: ["Live video", "of your desktop"] },
  { what: "Your voice", ours: ["Stays on", "your computer"], theirs: ["Streamed", "to the model"] },
  { what: "Systems", ours: ["Windows 11", "and macOS 13+"], theirs: ["macOS 26+,", "Windows later"] },
  { what: "Access", ours: ["Claude, ChatGPT", "or your own key"], theirs: ["ChatGPT Pro or", "Business Premium"] },
];

export const people = [
  { title: "Hands occupied", text: "Press the shortcut and speak. starfall handles the task while you stay on a call." },
  { title: "Less strain", text: "One sentence replaces hundreds of small movements. Long tasks take a single request." },
  { title: "Unfamiliar software", text: "You know the outcome you want, not where the menu is. Ask, and see how it is done." },
  { title: "Recurring work", text: "Reports, folders, forms. Describe the task, and return to the work that needs you." },
];

export const control = [
  { id: "asks", title: "Approval first", text: "Before it sends, pays, deletes, overwrites or signs in, it stops for your approval." },
  { id: "waits", title: "You can step in", text: "Move the mouse and it waits. Press Esc and it stops, whatever it was doing." },
  { id: "leaves", title: "No middleman", text: "Text from the window in use goes to the AI you chose. There is no starfall server in between." },
  { id: "voice", title: "Private by design", text: "Speech is transcribed on your own computer, not on a server. No audio ever leaves it." },
];

export const questions = [
  { q: "How does it compare with Skydive?", a: "Both operate a computer from what you say. Skydive is part of the ChatGPT app for Mac, runs on OpenAI’s models and watches a live video of the desktop. starfall is open source, runs on Windows and Mac, works with the model you choose and reads controls as text. Skydive can watch moving content continuously. starfall cannot." },
  { q: "Is it open source?", a: "Yes. The code that reads your screen, moves the pointer and decides when to ask is public. You can inspect it, build it yourself and contribute changes on GitHub." },
  { q: "Which models does it support?", a: "starfall works through the Claude Code or Codex you are signed in to, so it uses the Claude or ChatGPT plan you already have. It also accepts your own key from OpenAI, Anthropic, Google Gemini, OpenRouter, Groq, DeepSeek, Mistral or xAI, and models that run on your computer through Ollama or LM Studio." },
  { q: "Does it take screenshots?", a: "Not to navigate. It reads the names and states of the controls in a window. When text is not enough, as with a seat plan, a map or a chart, it takes a picture of that window only. Pictures can be turned off in Settings." },
  { q: "What leaves my computer?", a: "The AI you chose receives your request, the names of your apps and open windows, text from the windows it works in, and any picture it needs. Nothing passes through us. With a local model, nothing goes to an AI company at all. Speech is transcribed on your computer. A saved key is protected by your Windows sign-in, or kept in your Mac’s keychain." },
  { q: "Which apps does it work with?", a: "Any program that names its buttons and fields, which most do. There are no integrations to install. Where names are missing it can fall back on a picture, which is slower." },
  { q: "Can I keep using my mouse?", a: "starfall uses your real pointer, so every step is visible. The moment you move the mouse, it pauses and waits for you." },
  { q: "Can it send or buy without approval?", a: "Every payment needs your yes. Sending and deleting need one too, unless your own words asked for it. It knows these buttons by their English names, so supervise work that matters. Esc stops it at any moment." },
  { q: "Which languages are supported?", a: "Voice supports English today. You can write in any language your model understands." },
  { q: "Why does my computer warn me about it?", a: "starfall is not signed with a paid certificate yet, so Windows and macOS ask you to confirm the first start. On Windows, choose “More info”, then “Run anyway”. On a Mac, open System Settings, then Privacy & Security, and choose “Open Anyway”." },
  { q: "What does it need on a Mac?", a: "Apple silicon and macOS 13 or later. On first use, macOS asks you to allow Accessibility, so that starfall can click and type for you. The examples on this page show Windows." },
];
