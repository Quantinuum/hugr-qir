import re
from functools import partial
from importlib.resources import files
from pathlib import Path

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


def _normalize_debug_locations(message: str) -> str:
    # Guppy can report its own library sources as well as examples in this checkout.
    # Replace the installation paths first, as the venv can live in the checkout.
    for package in ("guppylang", "guppylang_internals"):
        directory = Path(str(files(package)))
        message = message.replace(f"{directory.resolve().as_posix()}/", f"{package}/")
        message = message.replace(f"{directory.as_posix()}/", f"{package}/")
    repository = GUPPY_EXAMPLES_DIR.resolve().parent
    message = message.replace(f"{repository.as_posix()}/", "")

    # The compiler sorts full paths, whose order can change with the install layout.
    def sort_locations(match: re.Match[str]) -> str:
        locations = match[1].split(", ")
        return "(at " + ", ".join(sorted(locations, key=_location_key)) + ")"

    return re.sub(
        r"\(at ((?:guppy_examples|guppylang(?:_internals)?)/[^\n)]+:\d+)\)",
        sort_locations,
        message,
    )


def _location_key(location: str) -> tuple[str, int]:
    path, _, line = location.rpartition(":")
    return path, int(line)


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
        ValueError, match=r"^Compilation failed(?: unexpectedly)?:"
    ) as error:
        compile_qir()

    if not skip_snapshot_checks:
        snapshot.snapshot_dir = UNSUPPORTED_SNAPSHOT_DIR
        message = str(error.value)
        if debug_mode:
            snapshot.snapshot_dir /= "debug"
            message = _normalize_debug_locations(message)
        snapshot.assert_match(message + "\n", guppy_file.stem + ".error")
