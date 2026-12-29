# Translation tools

These scripts produced the initial Rust source from the pinned Blood tree. They are kept for inspecting the translation. The final Rust includes manual ownership, type, runtime and control-flow edits.

From the repository root, set `B` to the pinned checkout, and `D` to an empty private directory for local parser caches. Use a fresh cache for a different checkout. `inventory.py` updates source.json. `generate.py regex walk bgrep` writes the initial translation under direct/ for comparison. The resulting files require manual edits before compilation. Run `python3 tools/check-translation.py "$B"` to validate the final tree without generating files.
