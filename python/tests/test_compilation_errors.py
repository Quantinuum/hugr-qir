"""Concise diagnostics without losing the underlying exception chain."""

import importlib
from pathlib import Path
from unittest.mock import Mock

import pytest
from click.testing import CliRunner
from hugr_qir._hugr_qir import CompilationError
from hugr_qir.cli import hugr_qir
from hugr_qir.hugr_to_qir import hugr_to_qir

cli_module = importlib.import_module("hugr_qir.cli")


@pytest.mark.parametrize("expected", [True, False])
def test_wrapper_classifies_by_type(
    monkeypatch: pytest.MonkeyPatch, *, expected: bool
) -> None:
    # Identical text must not cause an unexpected error to be misclassified.
    detail = "Program always panics: example"
    cause = CompilationError(detail) if expected else RuntimeError(detail)

    monkeypatch.setattr(cli_module, "cli", Mock(side_effect=cause))
    with pytest.raises(ValueError, match="HUGR-QIR compilation failed") as error:
        hugr_to_qir(b"", validate_qir=False)
    assert error.value.__cause__ is cause
    if expected:
        assert str(error.value) == f"HUGR-QIR compilation failed: {detail}"
    else:
        assert str(error.value) == (
            f"HUGR-QIR compilation failed unexpectedly: {detail}\n"
            "This may be a compiler bug. Please report it with a reproducing example."
        )


def test_cli_displays_error_without_traceback(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    cause = CompilationError("Program always panics: example")
    monkeypatch.setattr(cli_module, "cli", Mock(side_effect=cause))
    source = tmp_path / "input.hugr"
    source.touch()
    result = CliRunner().invoke(hugr_qir, [str(source)])
    assert result.exit_code == 1
    assert (
        result.output
        == "Error: HUGR-QIR compilation failed: Program always panics: example\n"
    )


@pytest.mark.parametrize("exception", [KeyboardInterrupt, SystemExit, GeneratorExit])
def test_wrapper_preserves_process_control_exceptions(
    monkeypatch: pytest.MonkeyPatch, exception: type[BaseException]
) -> None:
    monkeypatch.setattr(cli_module, "cli", Mock(side_effect=exception))
    with pytest.raises(exception):
        hugr_to_qir(b"", validate_qir=False)
