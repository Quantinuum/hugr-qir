import os
from pathlib import Path

import pytest
from click.testing import CliRunner
from hugr_qir.cli import hugr_qir

from tests.hugr_generation import GuppyExample, generate_guppy_example_dict

TEST_VERSION_OVERRIDE = "X.Y.Z"
os.environ["HUGR_QIR_VERSION_TEST_OVERRIDE"] = "true"

GUPPY_EXAMPLES_DIR = Path(__file__).parent / "../../guppy_examples"
GUPPY_EXAMPLES_DIR_GENERAL = GUPPY_EXAMPLES_DIR / "general"
GUPPY_EXAMPLES_DIR_QHO = GUPPY_EXAMPLES_DIR / "quantinuum-hardware-only"
GUPPY_EXAMPLES_DIR_WASM = GUPPY_EXAMPLES_DIR / "wasm"
TEST_DIR = Path(__file__).parent
SNAPSHOT_DIR = TEST_DIR / "snapshots"

# Within the cibuildwheels environments, ssa variable names tend to be slightly
# different, so verbatim snapshot tests do not pass. So we just test
# that generation works for the wheel builds
skip_snapshot_checks = os.getenv("CIBUILDWHEEL") == "1"


def pytest_configure(config: pytest.Config) -> None:
    if skip_snapshot_checks:
        config.issue_config_time_warning(
            UserWarning(
                "Detected tests running on cibuildwheel,"
                " so skipping all snapshot checks"
            ),
            stacklevel=2,
        )


def get_guppy_files() -> list[Path]:
    return [
        path
        for directory in (
            GUPPY_EXAMPLES_DIR_GENERAL,
            GUPPY_EXAMPLES_DIR_QHO,
            GUPPY_EXAMPLES_DIR_WASM,
        )
        for path in directory.glob("*.py")
    ]


def wasm_file_for(guppy_file: Path) -> Path | None:
    if guppy_file.parent == GUPPY_EXAMPLES_DIR_WASM:
        return guppy_file.with_suffix(".wasm")
    return None


def cli_on_hugr(hugr_file: Path, *args: str) -> None:
    runner = CliRunner()
    result = runner.invoke(hugr_qir, [str(hugr_file), *args])
    assert result.exit_code == 0, result.output


@pytest.fixture
def helios_wasm_file() -> Path:
    return TEST_DIR / Path("resources/helios.wasm")


@pytest.fixture
def h2_wasm_file() -> Path:
    return TEST_DIR / Path("resources/h2.wasm")


guppy_example_dict = generate_guppy_example_dict(get_guppy_files())
guppy_examples: list[GuppyExample] = [
    guppy_example for _, guppy_example in guppy_example_dict.items()
]
