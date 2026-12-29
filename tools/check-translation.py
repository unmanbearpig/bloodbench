"""Check the test inventory, the pin, and the source location of every translated test."""
import hashlib
import json
from pathlib import Path
import re
import sys

project = Path(__file__).resolve().parents[1]
inventory = json.loads((project / "source.json").read_text())
total = 0
for name, item in inventory.items():
    if len(sys.argv) > 1:
        original = Path(sys.argv[1]) / name
        if hashlib.sha256(original.read_bytes()).hexdigest() != item["sha256"]:
            raise ValueError(f"{original} differs from the pinned source")
    _, package, relative = name.split("/", 2)
    rust = project / package / "src" / Path(relative).with_suffix(".rs")
    code = rust.read_text()
    declarations = re.findall(r"^// " + re.escape(name) + r":\d+$", code, re.MULTILINE)
    if len(declarations) != item["declarations"] + len(item["tests"]):
        raise ValueError(f"Declaration count differs for {name}")
    want = [n for n, _ in item["tests"]]
    actual = [int(n) for n in re.findall(r'#\[test\]\s+fn test_\w+_(\d+)\(', code)]
    if actual != want:
        raise ValueError(f"Test locations differ for {name}: {actual} vs {want}")
    total += len(want)
assert total == 939, total
print(f"{len(inventory)} upstream files, {total} translated tests")
