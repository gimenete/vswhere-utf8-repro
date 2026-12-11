import json, os, subprocess, sys
CREATE_NO_WINDOW = 0x08000000
vswhere = os.path.join(os.environ["ProgramFiles(x86)"], "Microsoft Visual Studio", "Installer", "vswhere.exe")
print("arch", os.environ.get("PROCESSOR_ARCHITECTURE"), "vswhere exists", os.path.isfile(vswhere))
base = ["-all", "-prerelease", "-products", "*", "-sort", "-format", "json"]
for extra in ([], ["-utf8"]):
    r = subprocess.run([vswhere, *base, *extra], capture_output=True, creationflags=CREATE_NO_WINDOW)
    print(f"--- args extra={extra} exit={r.returncode} bytes={len(r.stdout)}")
    non_ascii = sorted({b for b in r.stdout if b > 0x7f})
    print("non-ascii bytes:", [hex(b) for b in non_ascii][:20])
    try:
        data = json.loads(r.stdout.decode("utf-8"))
        for i in data:
            print("  OK", i.get("displayName"), "|", i.get("description"), "|", i.get("productPath"), i.get("isComplete"), i.get("isLaunchable"))
    except Exception as e:
        print("  STRICT UTF-8 JSON PARSE FAILED:", type(e).__name__, e)
