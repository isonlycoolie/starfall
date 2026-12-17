// Stands in for GNU dlltool: passes the call to Zig's, without the options Zig does not know.
using System.Collections.Generic;
using System.Diagnostics;

class Dlltool {
  static int Main(string[] given) {
    var args = new List<string> { "dlltool" };
    for (int i = 0; i < given.Length; i++) {
      if (given[i] == "-f" || given[i] == "--temp-prefix") { i++; continue; }
      if (given[i] == "--64") continue;
      args.Add("\"" + given[i] + "\"");
    }
    var zig = Process.Start(new ProcessStartInfo("zig", string.Join(" ", args)) { UseShellExecute = false });
    zig.WaitForExit();
    return zig.ExitCode;
  }
}
