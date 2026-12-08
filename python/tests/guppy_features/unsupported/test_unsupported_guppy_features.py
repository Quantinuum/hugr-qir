from importlib.metadata import version
from pathlib import Path

import pytest
from packaging.version import Version
from pytest_snapshot.plugin import Snapshot

from tests.conftest import GUPPY_EXAMPLES_DIR
from tests.unsupported_examples import assert_unsupported_example

FEATURES_DIR = GUPPY_EXAMPLES_DIR / "guppy-features/unsupported"
FEATURES_FILES = list(FEATURES_DIR.glob("*.py"))


@pytest.mark.parametrize(
    "guppy_file",
    FEATURES_FILES,
    ids=[str(guppy_file.stem) for guppy_file in FEATURES_FILES],
)
def test_unsupported_features_fail(guppy_file: Path, snapshot: Snapshot) -> None:
    if guppy_file.stem == "collections-priority-queue" and Version(
        version("guppylang")
    ) >= Version("1.3"):
        pytest.skip("This priority queue example compiles with Guppy 1.3 or newer")
    assert_unsupported_example(guppy_file, snapshot)
