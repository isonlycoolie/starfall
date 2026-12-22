"""Prints what matters of a crash report of macOS: why it ended, and where the thread was that ended it."""
import json
import sys

text = open(sys.argv[1], encoding="utf-8").read().split("\n", 1)[1]
r = json.loads(text)
print("== crash report", r.get("osVersion", {}).get("train"), r.get("modelCode"))
for part in ("exception", "termination", "asi", "lastExceptionBacktrace"):
    if part != "lastExceptionBacktrace" and r.get(part):
        print(part, json.dumps(r[part])[:1500])


def show(frames):
    for f in frames[:60]:
        image = r["usedImages"][f["imageIndex"]].get("name", "?")
        print(f"  {image:32} {f.get('symbol', hex(f['imageOffset']))}")


if r.get("lastExceptionBacktrace"):
    print("exception thrown at")
    show(r["lastExceptionBacktrace"])
thread = next((t for t in r["threads"] if t.get("triggered")), None)
if thread:
    print("thread", thread.get("name") or thread.get("queue") or "without a name")
    show(thread["frames"])
