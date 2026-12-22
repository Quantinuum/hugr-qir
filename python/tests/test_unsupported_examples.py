from importlib.metadata import version
from importlib.resources import files
from pathlib import Path

import pytest
from hugr_qir.guppy_to_qir import guppy_to_qir_str
from hugr_qir.hugr_to_qir import to_qir_str
from packaging.version import Version
from pytest_snapshot.plugin import Snapshot

from tests.conftest import SNAPSHOT_DIR, skip_snapshot_checks
from tests.hugr_generation import GUPPY_EXAMPLES_DIR, load_py_module_from_path
from tests.unsupported_examples import compilation_failure


def _normalize_debug_locations(message: str) -> str:
    # Keep backslashes in quoted source and panic messages intact.
    message = "\n".join(
        line.replace("\\", "/")
        if line.startswith(("  --> ", "  At ", "    ["))
        else line
        for line in message.split("\n")
    )
    # Normalize Guppy's installation path before the checkout path.
    directory = Path(str(files("guppylang")))
    message = message.replace(f"{directory.resolve().as_posix()}/", "guppylang/")
    message = message.replace(f"{directory.as_posix()}/", "guppylang/")
    repository = GUPPY_EXAMPLES_DIR.resolve().parent
    return message.replace(f"{repository.as_posix()}/", "")


def test_windows_debug_locations() -> None:
    example = (GUPPY_EXAMPLES_DIR.resolve() / "loop.py").as_posix().replace("/", "\\")
    library = Path(str(files("guppylang"))).as_posix().replace("/", "\\")
    source = r'10 |     panic("a\nb")'
    message = f"  --> {example}:10:5\n{source}\n    [1] {library}\\std\\num.py:42"
    assert _normalize_debug_locations(message) == (
        f"  --> guppy_examples/loop.py:10:5\n{source}\n    [1] guppylang/std/num.py:42"
    )


# Wheel tests skip exact snapshots but still check the failing operations.
EXPRESSIONS = {
    "float-output": 'output("score"',
    "tag-duplicates": 'output("duplicated"',
    "runtime-divisor": "shot // random",
    "rng-random-advance": "r.random_advance",
    "non-qubit-barrier": "barrier(qbs, 9)",
    "non-unrollable-loops": "if not measure",
    "runtime-bound-loop": "for _ in range(i)",
}


@pytest.mark.parametrize("debug_mode", [False, True], ids=["default", "debug"])
@pytest.mark.parametrize(
    "path",
    sorted(GUPPY_EXAMPLES_DIR.resolve().glob("*/unsupported/*.py")),
    ids=lambda path: path.stem,
)
def test_unsupported_example(
    path: Path, snapshot: Snapshot, *, debug_mode: bool
) -> None:
    entry = load_py_module_from_path("guppy_example_mod", str(path)).main
    if path.stem == "collections-priority-queue":
        if debug_mode:
            assert guppy_to_qir_str(entry, debug_mode=True)
            return
        if Version(version("guppylang")) >= Version("1.3"):
            pytest.skip("This priority queue example compiles with Guppy 1.3 or newer")

    if debug_mode:
        message = compilation_failure(guppy_to_qir_str, entry, debug_mode=True)
    else:
        message = compilation_failure(to_qir_str, entry.compile().to_bytes())
        if path.stem in EXPRESSIONS:
            assert compilation_failure(guppy_to_qir_str, entry) == message

    has_site = path.stem not in {"no-output", "no-measurement"}
    assert ("`debug_mode=True`" in message) == (has_site and not debug_mode)
    assert (str(path) in message) == (has_site and debug_mode)
    directory = SNAPSHOT_DIR / "unsupported"
    if debug_mode and has_site:
        directory /= "debug"
        if expression := EXPRESSIONS.get(path.stem):
            assert f"  --> {path}:" in message
            lines = enumerate(path.read_text().splitlines(), 1)
            matches = [f"{i} | {line}" for i, line in lines if expression in line]
            assert matches
            for line in matches:
                assert line in message
        message = _normalize_debug_locations(message)
    snapshot.snapshot_dir = directory
    name = path.stem + ".error"
    if skip_snapshot_checks:
        assert message.splitlines()[0] == (directory / name).read_text().splitlines()[0]
    else:
        snapshot.assert_match(message + "\n", name)
