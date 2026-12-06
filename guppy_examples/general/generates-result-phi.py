from typing import no_type_check

from guppylang import guppy, qubit
from guppylang.std.builtins import output
from guppylang.std.qsystem import measure_and_reset
from guppylang.std.quantum import discard, h, measure, x


@guppy
@no_type_check
def main() -> None:
    ctrl = qubit()
    q = qubit()
    h(ctrl)
    if measure(ctrl).read():
        x(q)
        res = measure(q).read()
    else:
        res = measure_and_reset(q).read()
        discard(q)
    output("r", res)
