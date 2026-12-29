"""Check the Rust builds against the bgrep output recorded in our review.

Usage: verify-tree.py /path/to/anomalyco/blood-at-v0.0.19
"""
from pathlib import Path
import hashlib
import subprocess
import sys
import tempfile

repo = Path(__file__).resolve().parents[1]
source = Path(sys.argv[1]).resolve()
pin = '2d107f137191b2c89b36998034017627a48fbf34'
if subprocess.check_output(['git', '-C', source, 'rev-parse', 'HEAD'], text=True).strip() != pin:
    raise ValueError('Expected the original v0.0.19 checkout')


def verify(cwd, args, expected):
    for feature in ['safe', 'unsafe']:
        binary = repo / 'target' / 'release' / ('bgrep-' + feature)
        result = subprocess.check_output([binary, '--no-config', *args], cwd=cwd)
        # Normalize traversal order, retaining duplicate lines and terminators.
        lines = sorted(result.splitlines(keepends=True))
        digest = hashlib.sha256(b''.join(lines)).hexdigest()
        print(feature, args, len(lines), len(result), digest)
        if digest != expected:
            raise ValueError('Output diverged from the Blood reference')


with tempfile.TemporaryDirectory(dir=Path.home() / 'codex-tmp') as tmp:
    work = Path(tmp)
    (work / 'src').symlink_to(source, target_is_directory=True)
    verify(work, ['-j1', '-n', 'pub fn', 'src/compiler'],
           '73ea82259cdd070b5a5af853b0cec4b00e609eaa312e36dab4169cf97ecc1737')
    # apps/bdev/bench/cli/corpus.blood, cli_gen_tree
    exts = ['log']*4 + ['txt']*3 + ['blood']*2 + ['json']
    for d in range(100):
        directory = work / 'corpus/tree' / f'd{d:02}'
        directory.mkdir(parents=True)
        for f in range(100):
            i = 100*d + f
            body = f'alpha beta gamma delta {i}\n'
            if i % 37 == 0:
                body = f'alpha beta gamma\nNEEDLE_A file {i}\n'
            (directory / f'file_{f:03}.{exts[i%10]}').write_text(body)
    for threads in ['-j1', '-j4']:
        verify(work, [threads, '-c', 'NEEDLE_A', 'corpus/tree'],
               '1d24c1f5dd70a47fa147b49148cc9ed2c37d1c2d7cdf3d4f510be3daf59259c0')
