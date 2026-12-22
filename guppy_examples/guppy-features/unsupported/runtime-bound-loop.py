from guppylang import guppy, qubit
from guppylang.std.builtins import output
from guppylang.std.qsystem.utils import get_current_shot
from guppylang.std.quantum import h, measure


@guppy
def main() -> None:
    q = qubit()
    i = get_current_shot()
    for _ in range(i):
        h(q)
    output("q", measure(q).read())
