from importlib.metadata import version
from pathlib import Path

import pytest
from hugr_qir.hugr_to_qir import to_qir_str
from packaging.version import Version
from pytest_snapshot.plugin import Snapshot

from tests.conftest import (
    GUPPY_EXAMPLES_DIR,
    skip_snapshot_checks,
)
from tests.hugr_generation import guppy_to_hugr_binary

SUPPORTED_FEATURES_DIR = GUPPY_EXAMPLES_DIR / "guppy-features/supported"
SUPPORTED_FEATURES_FILES = list(SUPPORTED_FEATURES_DIR.glob("*.py"))
SNAPSHOT_DIR = Path(__file__).parent / "snapshots"


@pytest.mark.parametrize(
    "guppy_file",
    SUPPORTED_FEATURES_FILES,
    ids=[str(guppy_file.stem) for guppy_file in SUPPORTED_FEATURES_FILES],
)
def test_supported_guppy_features(guppy_file: Path, snapshot: Snapshot) -> None:
    snapshot.snapshot_dir = SNAPSHOT_DIR
    hugr_bin = guppy_to_hugr_binary(guppy_file)
    qir = to_qir_str(hugr_bin)
    if not skip_snapshot_checks:
        snapshot.assert_match(
            qir,
            str(Path(guppy_file.stem).with_suffix(".ll")),
        )


@pytest.mark.skipif(
    Version(version("guppylang")) < Version("1.3"),
    reason="This priority queue example requires Guppylang 1.3 or newer",
)
def test_priority_queue_compiles() -> None:
    guppy_file = (
        GUPPY_EXAMPLES_DIR / "guppy-features/unsupported/collections-priority-queue.py"
    )
    hugr_bin = guppy_to_hugr_binary(guppy_file)
    to_qir_str(hugr_bin, validate_qir=True)
