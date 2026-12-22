from guppylang import guppy, qubit
from guppylang.std.builtins import output
from guppylang.std.quantum import measure


@guppy
def main() -> None:
    output("q", measure(qubit()).read())
    output("score", 0.25)
