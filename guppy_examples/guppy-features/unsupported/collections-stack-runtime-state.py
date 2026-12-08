import sys
from typing import no_type_check

from guppylang import guppy
from guppylang.std.builtins import output, qubit
from guppylang.std.collections.stack import empty_stack
from guppylang.std.qsystem.utils import get_current_shot
from guppylang.std.quantum import discard, measure, x


@guppy
@no_type_check
def main() -> None:
    # The stack's depth and top qubit depend on multiple runtime branches, so
    # its internal storage and panic checks cannot be removed for QIR.
    stack = empty_stack[qubit, 3]()
    stack.push(qubit())
    second = qubit()
    third = qubit()
    shot = get_current_shot()
    push_second = shot % 2 == 0
    push_third = (shot // 2) % 2 == 0
    if push_second:
        stack.push(second)
    else:
        discard(second)
    if push_third:
        stack.push(third)
    else:
        discard(third)

    top = stack.pop()
    x(top)
    output("stack_top", measure(top).read())
    if push_second:
        discard(stack.pop())
    if push_third:
        discard(stack.pop())
    stack.discard_empty()


if __name__ == "__main__":
    sys.stdout.buffer.write(main.compile().to_bytes())
