"""Check the exact proof and production snapshot, including untracked files."""
from hashlib import sha256
from pathlib import Path
import tomllib

manifest = Path(__file__).resolve().parents[1] / "formal-manifest.toml"
root = manifest.parents[1]
with manifest.open("rb") as source:
    spec = tomllib.load(source)

covered = {path for suite in spec["suite"] for path in suite["covered_files"]}
digests = spec["sha256"]
if covered != set(digests):
    raise SystemExit(f"Unpaired coverage and digest entries: {covered ^ set(digests)}")
changed = []
for name, expected in digests.items():
    path = root / name
    if not path.is_file() or sha256(path.read_bytes()).hexdigest() != expected:
        changed.append(name)
if changed:
    raise SystemExit("Review and rerun affected proofs before refreshing the manifest:\n"
                     + "\n".join(sorted(changed)))
print(f"Formal snapshot matches all {len(covered)} recorded files.")
