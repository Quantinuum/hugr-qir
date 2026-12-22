from collections.abc import Callable, Generator
from contextlib import contextmanager
from typing import Literal, ParamSpec

import pytest

P = ParamSpec("P")


def compilation_failure(
    compile_qir: Callable[P, object], *args: P.args, **kwargs: P.kwargs
) -> str:
    with pytest.raises(ValueError, match=r"^HUGR-QIR compilation failed:") as error:
        compile_qir(*args, **kwargs)
    return str(error.value)


@contextmanager
def expect_panic(
    certainty: Literal["may", "will"], reason: str
) -> Generator[None, None, None]:
    with pytest.raises(
        ValueError, match=f"The program {certainty} panic at runtime"
    ) as error:
        yield
    assert f'Code can panic with message: "{reason}"' in str(error.value)
