"""Link real SQLite replays without changing any workspace Cargo manifest."""
import json
from pathlib import Path
import subprocess
import tempfile

source = Path(__file__).with_name("db.rs")
build = subprocess.check_output([
    "cargo", "build", "--locked", "--message-format=json-render-diagnostics",
    "-p", "server-db", "-p", "kernel", "-p", "tokio",
], text=True)
artifacts = {}
dirs = set()
for line in build.splitlines():
    row = json.loads(line)
    if row["reason"] != "compiler-artifact":
        continue
    for name in row["filenames"]:
        path = Path(name)
        dirs.add(path.parent)
        if path.suffix == ".rlib":
            artifacts[row["target"]["name"]] = path

with tempfile.TemporaryDirectory(prefix="solvane-db-replay-") as tmp:
    test = Path(tmp) / "database"
    args = ["rustc", "--edition=2024", "--test", "-Dwarnings", source, "-o", test]
    for folder in sorted(dirs):
        args.extend(["-L", f"dependency={folder}"])
    for crate in ["server_db", "kernel", "tokio"]:
        args.extend(["--extern", f"{crate}={artifacts[crate]}"])
    subprocess.run(args, check=True)
    subprocess.run([test], check=True)
