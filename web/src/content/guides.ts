import type { Page } from "./pages";

const settings = "Open Settings in starfall and go to “Your AI”.";
const key = (name: string, where: string): Page => ({
  lead: `Use ${name} in starfall with your own key.`,
  sections: [
    { title: "Connect it", steps: [settings, `Choose “Your own key”, then ${name} in the list of services.`, `Paste your key and choose Connect. “Get a key” opens the page of ${name} where you make one.`, "Pick a model. starfall suggests one to begin with."], link: { label: `Keys of ${name}`, href: where } },
    { title: "What it costs", text: [`${name} bills you for what you use, at its own prices. starfall adds nothing. A quick model is right for most jobs and costs the least.`] },
    { title: "Where the key is kept", text: ["On your computer only. It is locked with your Windows sign-in, or kept in the Keychain on a Mac."] },
  ],
});
const local = (name: string, address: string, where: string, start: string): Page => ({
  lead: `Use a model that runs on your own computer, through ${name}. No key is needed, and nothing goes to an AI company.`,
  sections: [
    { title: "Connect it", steps: [start, settings, `Choose “Your own key”, then ${name} in the list of services.`, "Choose Connect and pick your model."], link: { label: `Get ${name}`, href: where } },
    { title: "Choosing a model", text: ["starfall asks a lot of a model: it has to follow a strict format and plan several steps ahead. Small models often make mistakes. Use the largest one your computer runs at a good speed."] },
    { title: "If it does not connect", text: [`Check that ${name} is running. starfall looks for it at ${address}.`] },
  ],
});

export const guides: Record<string, Page> = {
  "/guides/getting-started": {
    lead: "From the download to your first request.",
    sections: [
      { title: "On Windows 11", steps: ["Download starfall for Windows and open the file.", "If Windows says it protected your PC, choose “More info”, then “Run anyway”.", "Choose “Install”. It takes about a minute and needs no administrator.", "starfall opens. Later you find it in the Start menu."] },
      { title: "On a Mac", steps: ["Download starfall for Mac, open the file and drag starfall into Applications.", "Open starfall. macOS says that it could not check it. Close that message.", "Open System Settings, then Privacy & Security. Scroll down to the message about starfall and choose “Open Anyway”.", "When macOS asks, allow Accessibility. starfall needs it to read and use your apps."] },
      { title: "Why your computer warns you", text: ["starfall does not have a paid signing certificate yet, so Windows and macOS cannot tell you who made it. The code is public, the downloads are built from it on GitHub, and you can build it yourself instead. Download it only from this site or from our page on GitHub."] },
      { title: "Connect your AI", text: ["starfall uses an AI you already have. With a Claude or ChatGPT plan, install Claude Code or Codex. starfall finds it by itself and tells you if something is missing. You can also use your own key, or a model on your computer."] },
      { title: "Your first request", text: ["Press Ctrl Shift Space, or Control Shift Space on a Mac. Say or type something small, such as “open Calculator and work out 18 percent of 4,200”. Touch the mouse and it waits. Press Esc and it stops."] },
    ],
  },
  "/guides/claude": {
    lead: "Use the Claude plan you already pay for. No key is needed.",
    sections: [
      { title: "Connect it", steps: ["Install Claude Code on this computer.", "Open Settings in starfall and choose Claude.", "If you are not signed in yet, choose “Sign in to Claude Code”. It opens in your browser."], link: { label: "Get Claude Code", href: "https://claude.com/product/claude-code" } },
      { title: "If it is not found", text: ["starfall finds Claude Code by itself, also when you install it while starfall is open. If it does not, open Settings, choose Claude, and then “Choose the program” to show where it is. If you are signed out, the button to sign in is in the same place."] },
      { title: "What to know", text: ["starfall talks to the Claude Code on your computer and never sees your login. What it does counts toward the limits of your plan. Claude Code’s own tools are turned off: the AI has starfall’s actions and nothing else."] },
    ],
  },
  "/guides/chatgpt": {
    lead: "Use the ChatGPT plan you already pay for. No key is needed.",
    sections: [
      { title: "Connect it", steps: ["Install Codex on this computer. The Codex app works too.", "Open Settings in starfall and choose ChatGPT.", "If you are not signed in yet, choose “Sign in to Codex”. It opens in your browser."], link: { label: "Get Codex", href: "https://openai.com/codex" } },
      { title: "If it is not found", text: ["starfall finds Codex by itself, also when you install it while starfall is open. If it does not, open Settings, choose ChatGPT, and then “Choose the program” to show where it is. If you are signed out, the button to sign in is in the same place."] },
      { title: "What to know", text: ["starfall talks to the Codex on your computer and never sees your login. What it does counts toward the limits of your plan. Codex’s own tools are turned off: the AI has starfall’s actions and nothing else."] },
    ],
  },
  "/guides/gemini": key("Google Gemini", "https://aistudio.google.com/apikey"),
  "/guides/openrouter": key("OpenRouter", "https://openrouter.ai/keys"),
  "/guides/ollama": local("Ollama", "http://localhost:11434", "https://ollama.com", "Install Ollama and download a model with it."),
  "/guides/lm-studio": local("LM Studio", "http://localhost:1234", "https://lmstudio.ai", "Install LM Studio, download a model and start its local server."),
  "/guides/voice": {
    lead: "Speak instead of typing. Your words are recognized on your own computer.",
    sections: [
      { title: "Start speaking", text: ["Choose the microphone, or press Ctrl Shift Space (Control Shift Space on a Mac). Your words appear as you say them. When you pause at the end of a sentence, starfall begins."] },
      { title: "Speak while it works", text: ["You do not have to wait. Correct it, add something, or say “stop”. starfall pauses, listens and goes on with what you meant."] },
      { title: "Head start", text: ["Turn it on in Settings, and opening and scrolling begin while you are still speaking. It is off at first."] },
      { title: "Good to know", text: ["Voice understands English today. The sound never leaves your computer; only the written words go to your AI. The first time you speak, the voice takes a few seconds to load. If it cannot listen, starfall says why, and Settings shows whether your microphone is ready."] },
    ],
  },
  "/guides/shortcuts": {
    lead: "Three things to remember.",
    sections: [
      { title: "Open starfall", text: ["Ctrl Shift Space on Windows, Control Shift Space on a Mac. It works in every app."] },
      { title: "Stop", text: ["Esc stops the work at any moment. So does saying “stop”."] },
      { title: "Make it wait", text: ["Move or click the mouse. starfall lets go of the pointer and continues after you do."] },
      { title: "Requests that need no AI", text: ["Simple ones run at once, even before you connect an AI: “scroll down”, “open Word”, “click Save, then press Enter”, “copy that and paste it”."] },
    ],
  },
};
