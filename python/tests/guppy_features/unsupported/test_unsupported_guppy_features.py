from importlib.metadata import version
from pathlib import Path

import pytest
from hugr_qir.guppy_to_qir import guppy_to_qir_str
from packaging.version import Version
from pytest_snapshot.plugin import Snapshot

from tests.conftest import GUPPY_EXAMPLES_DIR
from tests.hugr_generation import load_py_module_from_path
from tests.unsupported_examples import assert_unsupported_example

FEATURES_DIR = GUPPY_EXAMPLES_DIR / "guppy-features/unsupported"
FEATURES_FILES = list(FEATURES_DIR.glob("*.py"))


@pytest.mark.parametrize("debug_mode", [False, True], ids=["default", "debug"])
@pytest.mark.parametrize(
    "guppy_file",
    FEATURES_FILES,
    ids=[str(guppy_file.stem) for guppy_file in FEATURES_FILES],
)
def test_unsupported_features_fail(
    guppy_file: Path, snapshot: Snapshot, *, debug_mode: bool
) -> None:
    if guppy_file.stem == "collections-priority-queue":
        if debug_mode:
            example = load_py_module_from_path(
                "guppy_example_mod", str(guppy_file.resolve())
            )
            assert guppy_to_qir_str(example.main, debug_mode=True)
            return
        if Version(version("guppylang")) >= Version("1.3"):
            pytest.skip("This priority queue example compiles with Guppy 1.3 or newer")
    assert_unsupported_example(guppy_file, snapshot, debug_mode=debug_mode)
