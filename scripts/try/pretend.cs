// Pretends to be Claude Code or Codex, whichever its file is called, in every state they can be in. The state stands in
// "state.txt" beside it: fine, signed-out, silent, broken, old, limit, offline, dies, no-model.
// csc /nologo /out:codex.exe pretend.cs
using System;
using System.IO;
using System.Text.RegularExpressions;
using System.Threading;

static class Pretend {
    static string state;
    static bool codex;

    static void Say(string json) { Console.Out.WriteLine(json); Console.Out.Flush(); }
    static string Quoted(string s) { return "\"" + s.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\n", "\\n") + "\""; }

    static int Main(string[] args) {
        var me = System.Reflection.Assembly.GetEntryAssembly().Location;
        codex = Path.GetFileName(me).StartsWith("codex");
        var file = Path.Combine(Path.GetDirectoryName(me), "state.txt");
        state = File.Exists(file) ? File.ReadAllText(file).Trim() : "fine";
        var asked = string.Join(" ", args);
        if (state == "broken") return 3;
        if (state == "silent") Thread.Sleep(Timeout.Infinite);
        if (asked == "--version") { Console.WriteLine(codex ? "codex-cli 9.9.9" : "9.9.9 (Claude Code)"); return 0; }
        if (asked == "login status" || asked == "auth status") {
            var signedIn = state != "signed-out";
            if (codex) Console.Error.WriteLine(signedIn ? "Logged in using ChatGPT" : "Not logged in");
            else Say("{\"loggedIn\": " + (signedIn ? "true" : "false") + "}");
            return signedIn ? 0 : 1;
        }
        if (asked == "login" || asked == "auth login") { Thread.Sleep(3000); File.WriteAllText(file, "fine"); return 0; }
        if (state == "old") { Console.Error.WriteLine("error: unrecognized option"); return 2; }
        string line;
        var turns = 0;
        while ((line = Console.In.ReadLine()) != null) {
            if (codex) Codex(line, ref turns); else Claude(line, ref turns);
        }
        return 0;
    }

    static string Answer(int turns) { return turns == 1 ? "look" : "done \"I am a pretend AI, and I heard you.\""; }

    static void Codex(string line, ref int turns) {
        var id = Regex.Match(line, "\"id\":(\\d+)").Groups[1].Value;
        var method = Regex.Match(line, "\"method\":\"([^\"]+)\"").Groups[1].Value;
        if (id == "") return;
        var result = "{}";
        if (method == "thread/start") result = "{\"thread\":{\"id\":\"t1\"}}";
        if (method == "model/list") result = "{\"data\":[{\"model\":\"gpt-other\",\"isDefault\":true}]}";
        if (method == "account/rateLimits/read") {
            var until = (long)(DateTime.UtcNow - new DateTime(1970, 1, 1)).TotalSeconds + 7800;
            result = "{\"rateLimits\":{\"primary\":{\"usedPercent\":100,\"resetsAt\":" + until + "}}}";
        }
        if (method == "turn/start") result = "{\"turn\":{\"id\":\"u1\"}}";
        Say("{\"id\":" + id + ",\"result\":" + result + "}");
        if (method != "turn/start") return;
        turns++;
        if (state == "dies" && turns > 1) Environment.Exit(1);
        var wrong = state == "signed-out" ? "\"unauthorized\"" : state == "limit" ? "\"usageLimitExceeded\"" : state == "no-model" && line.Contains("gpt-6") ? "\"other\"" : null;
        while (state == "offline") {
            Say("{\"method\":\"error\",\"params\":{\"willRetry\":true,\"error\":{\"message\":\"Reconnecting... waiting for network\",\"codexErrorInfo\":{\"responseStreamDisconnected\":{\"httpStatusCode\":null}}}}}");
            Thread.Sleep(2000);
        }
        if (wrong != null) {
            Say("{\"method\":\"turn/completed\",\"params\":{\"turn\":{\"status\":\"failed\",\"error\":{\"message\":\"model_not_found\",\"codexErrorInfo\":" + wrong + "}}}}");
            return;
        }
        Say("{\"method\":\"item/agentMessage/delta\",\"params\":{\"itemId\":\"i\",\"delta\":" + Quoted(Answer(turns)) + "}}");
        Say("{\"method\":\"turn/completed\",\"params\":{\"turn\":{\"status\":\"completed\"}}}");
    }

    static void Claude(string line, ref int turns) {
        turns++;
        if (state == "dies" && turns > 1) Environment.Exit(1);
        while (state == "offline") {
            Say("{\"type\":\"system\",\"subtype\":\"api_retry\",\"error\":\"unknown\",\"error_status\":null}");
            Thread.Sleep(2000);
        }
        if (state == "limit" || state == "signed-out") {
            Say("{\"type\":\"assistant\",\"error\":\"" + (state == "limit" ? "rate_limit" : "authentication_failed") + "\"}");
            Say("{\"type\":\"result\",\"is_error\":true,\"result\":\"no\"}");
            return;
        }
        Say("{\"type\":\"stream_event\",\"event\":{\"delta\":{\"text\":" + Quoted(Answer(turns)) + "}}}");
        Say("{\"type\":\"result\",\"is_error\":false,\"result\":\"\"}");
    }
}
