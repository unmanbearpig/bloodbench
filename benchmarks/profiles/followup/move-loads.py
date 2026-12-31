"""Move the first two vector loads and their address calculations past the second guard."""
from pathlib import Path
import sys

ir = Path(sys.argv[1]).read_text().splitlines(keepends=True)
fn = next(i for i, line in enumerate(ir) if line.startswith("define ") and ".alt_next_pair2_exact$" in line)
start = next(i for i in range(fn, len(ir)) if ir[i].startswith("  %lld_p_1.i30 = "))
end = next(i for i in range(start, len(ir)) if ir[i].startswith("  %lnb_c_22.i54 = "))
assert sum("load <32 x i8>" in s for s in ir[start:start+4]) == 2
assert any("br i1 %ls_b_2.i," in s for s in ir[start+4:end])
ir[start:end] = ir[start+4:end] + ir[start:start+4]
sys.stdout.writelines(ir)
