from collections.abc import Generator
from contextlib import contextmanager
from functools import partial
from importlib.resources import files
from pathlib import Path
from typing import Literal

import pytest
from hugr_qir.guppy_to_qir import guppy_to_qir_str
from hugr_qir.hugr_to_qir import to_qir_str
from pytest_snapshot.plugin import Snapshot

from tests.conftest import skip_snapshot_checks
from tests.hugr_generation import (
    GUPPY_EXAMPLES_DIR,
    guppy_to_hugr_binary,
    load_py_module_from_path,
)

UNSUPPORTED_SNAPSHOT_DIR = Path(__file__).parent / "snapshots" / "unsupported"


@contextmanager
def expect_panic(
    certainty: Literal["may", "will"], reason: str
) -> Generator[None, None, None]:
    with pytest.raises(
        ValueError, match=f"The program {certainty} panic at runtime"
    ) as error:
        yield
    assert f'Code can panic with message: "{reason}"' in str(error.value)


def _normalize_debug_locations(message: str) -> str:
    # Normalize Guppy's installation path before the checkout path.
    directory = Path(str(files("guppylang")))
    message = message.replace(f"{directory.resolve().as_posix()}/", "guppylang/")
    message = message.replace(f"{directory.as_posix()}/", "guppylang/")
    repository = GUPPY_EXAMPLES_DIR.resolve().parent
    return message.replace(f"{repository.as_posix()}/", "")


def assert_unsupported_example(
    guppy_file: Path, snapshot: Snapshot, *, debug_mode: bool
) -> None:
    if debug_mode:
        example = load_py_module_from_path(
            "guppy_example_mod", str(guppy_file.resolve())
        )
        compile_qir = partial(guppy_to_qir_str, example.main, debug_mode=True)
    else:
        compile_qir = partial(to_qir_str, guppy_to_hugr_binary(guppy_file))

    with pytest.raises(
        ValueError, match=r"^HUGR-QIR compilation failed(?: unexpectedly)?:"
    ) as error:
        compile_qir()

    if not skip_snapshot_checks:
        snapshot.snapshot_dir = UNSUPPORTED_SNAPSHOT_DIR
        message = str(error.value)
        if debug_mode:
            snapshot.snapshot_dir /= "debug"
            message = _normalize_debug_locations(message)
        snapshot.assert_match(message + "\n", guppy_file.stem + ".error")
