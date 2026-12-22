import sys
from pathlib import Path
from typing import no_type_check
from unittest.mock import patch

import pytest
from click.testing import CliRunner
from guppylang import guppy, qubit
from guppylang.defs import GuppyFunctionDefinition
from guppylang.std.angles import angle
from guppylang.std.builtins import output
from guppylang.std.platform import panic
from guppylang.std.qsystem.utils import get_current_shot
from guppylang.std.quantum import h, measure
from hugr.debug_info import DICompileUnit
from hugr.metadata import HugrDebugInfo
from hugr_qir.cli import hugr_qir
from hugr_qir.guppy_to_qir import guppy_to_qir_bytes, guppy_to_qir_str
from hugr_qir.hugr_to_qir import hugr_to_qir

from tests.hugr_generation import GUPPY_EXAMPLES_DIR, load_py_module_from_path
from tests.unsupported_examples import compilation_failure

FEATURES = (GUPPY_EXAMPLES_DIR / "guppy-features").resolve()
UNSUPPORTED = FEATURES / "unsupported"
GUPPY_SOURCE_WARNING = "Warning: Guppy source locations may be inaccurate"


def _entrypoint(path: Path) -> GuppyFunctionDefinition:
    return load_py_module_from_path("guppy_diagnostic", str(path)).main


def _wrapper(example: Path) -> GuppyFunctionDefinition:
    helper = _entrypoint(example)

    @guppy
    def wrapper() -> None:
        helper()

    return wrapper


def _cli_failure(binary: Path, *roots: Path) -> str:
    args = [str(binary)]
    for root in roots:
        args.extend(["--source-root", str(root)])
    result = CliRunner().invoke(hugr_qir, args)
    assert result.exit_code == 1, result.output
    assert result.output.startswith("Error: HUGR-QIR compilation failed:")
    return result.output


@pytest.mark.parametrize(
    ("name", "certainty", "expression", "annotation"),
    [
        (
            "panic-unconditional",
            "will",
            "panic(",
            'Panics with error: "Required input is missing"',
        ),
        (
            "panic-conditional-nat",
            "may",
            "nat(get_current_shot() - 5)",
            'Can panic with message: "is_to_u called on negative value"',
        ),
    ],
)
def test_cross_file_panic(
    name: str, certainty: str, expression: str, annotation: str
) -> None:
    example = UNSUPPORTED / f"{name}.py"
    entry = _wrapper(example)
    message = compilation_failure(guppy_to_qir_str, entry, debug_mode=True)
    assert f"The program {certainty} panic at runtime" in message
    assert GUPPY_SOURCE_WARNING not in message
    assert "`debug_mode=True`" not in message
    lines = enumerate(example.read_text().splitlines(), 1)
    number, line = next((i, line) for i, line in lines if expression in line)
    assert f"{example}:{number}:" in message
    assert f"{number} | {line}" in message
    caller = message.split(f"  --> {__file__}:")[1].split("\n  --> ")[0]
    assert " |         helper()\n" in caller
    labels = " ".join(line.partition("|")[2].strip() for line in caller.splitlines())
    assert f"^ {annotation}" in labels


@pytest.mark.parametrize("name", ["panic-unconditional", "panic-conditional-nat"])
def test_panic_diagnostics_across_apis(name: str) -> None:
    example = UNSUPPORTED / f"{name}.py"
    entry = _wrapper(example)
    normal = compilation_failure(guppy_to_qir_str, entry)
    assert str(example) not in normal
    assert "\n\n  For source locations," in normal
    assert "`entrypoint.with_minimal_opt().compile(debug_mode=True)`" in normal
    assert "`debug_mode=True`" in normal
    assert compilation_failure(guppy_to_qir_bytes, entry) == normal
    assert compilation_failure(hugr_to_qir, entry.compile()) == normal

    debug = compilation_failure(guppy_to_qir_str, entry, debug_mode=True)
    assert debug.splitlines()[0] == normal.splitlines()[0]
    assert compilation_failure(guppy_to_qir_bytes, entry, debug_mode=True) == debug
    package = entry.with_minimal_opt().compile(debug_mode=True)
    direct = compilation_failure(
        hugr_to_qir, package, source_roots=[FEATURES, Path(__file__).parent]
    )
    heading, warning, body = direct.split("\n\n", 2)
    assert GUPPY_SOURCE_WARNING in warning
    assert f"{heading}\n\n{body}" == debug


def test_source_roots_exclude_compile_caller() -> None:
    entry = _entrypoint(UNSUPPORTED / "panic-unconditional.py")
    with patch("hugr_qir.guppy_to_qir.to_qir_str") as convert:
        guppy_to_qir_str(entry, debug_mode=True)
    assert convert.call_args.kwargs["source_roots"] == [UNSUPPORTED]


@pytest.mark.parametrize("as_bytes", [False, True])
def test_precompiled_locations_without_source_access(*, as_bytes: bool) -> None:
    example = UNSUPPORTED / "panic-unconditional.py"
    package = _entrypoint(example).compile(debug_mode=True)
    message = compilation_failure(
        hugr_to_qir, package.to_bytes() if as_bytes else package
    )
    assert "The program will panic at runtime" in message
    assert f"At {example}:" in message
    assert "-->" not in message
    assert "`debug_mode=True`" not in message
    assert GUPPY_SOURCE_WARNING not in message


def _copy_example(
    tmp_path: Path, name: str, *, replace: tuple[str, str] | None = None
) -> Path:
    source = UNSUPPORTED / f"{name}.py"
    text = source.read_text()
    dest = tmp_path / source.name
    dest.write_text(text.replace(*replace) if replace else text)
    return dest


def test_relative_debug_filename(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    directory = tmp_path / "source files"
    directory.mkdir()
    source = _copy_example(directory, "panic-unconditional")
    package = _entrypoint(source).with_minimal_opt().compile(debug_mode=True)
    module = package.modules[0]
    metadata = module[module.module_root].metadata
    unit = metadata.get(HugrDebugInfo)
    assert isinstance(unit, DICompileUnit)
    unit.file_table[unit.file_table.index(str(source))] = source.name
    monkeypatch.chdir(tmp_path)
    (tmp_path / source.name).write_text(source.read_text().replace("panic(", "wrong("))

    for location in (str(directory), directory.as_uri(), "unknown"):
        unit.directory = location
        metadata[HugrDebugInfo] = unit
        message = compilation_failure(hugr_to_qir, package, source_roots=[tmp_path])
        assert "wrong(" not in message
        assert ("panic(" in message) == (location != "unknown")
        assert f"{source.name}:11" in message


def test_fallback_escapes_control_characters_in_filenames() -> None:
    source = UNSUPPORTED / "panic-unconditional.py"
    package = _entrypoint(source).compile(debug_mode=True)
    module = package.modules[0]
    metadata = module[module.module_root].metadata
    unit = metadata.get(HugrDebugInfo)
    assert isinstance(unit, DICompileUnit)
    unit.file_table[unit.file_table.index(str(source))] = "test\nfile.py"
    metadata[HugrDebugInfo] = unit
    message = compilation_failure(hugr_to_qir, package)
    assert r"At test\nfile.py:11" in message


def test_cli_source_access(tmp_path: Path) -> None:
    source = _copy_example(tmp_path, "panic-unconditional")
    binary = tmp_path / "test.hugr"
    binary.write_bytes(
        _entrypoint(source).with_minimal_opt().compile(debug_mode=True).to_bytes()
    )
    fallback = _cli_failure(binary)
    assert fallback.startswith(
        "Error: HUGR-QIR compilation failed: The program will panic at runtime\n"
    )
    assert (
        f'At {source}:11\n    Code can panic with message: "Required input is missing"'
        in fallback
    )
    assert "-->" not in fallback
    assert "measure(qubit())" not in fallback
    assert _cli_failure(binary, FEATURES) == fallback

    excerpt = (
        f"  --> {source}:11:5\n"
        "   |\n"
        '10 |     output("q", measure(qubit()).read())\n'
        '11 |     panic("Required input is missing")\n'
        '   |     ^ Panics with error: "Required input is missing"'
    )
    assert excerpt in _cli_failure(binary, FEATURES, tmp_path)
    source.unlink()
    assert _cli_failure(binary, tmp_path) == fallback


@pytest.mark.skipif(
    sys.platform == "win32", reason="Creating symlinks requires privileges"
)
def test_source_access_stays_inside_root(tmp_path: Path) -> None:
    root = tmp_path / "trusted"
    root.mkdir()
    source = _copy_example(root, "panic-unconditional")
    package = _entrypoint(source).compile(debug_mode=True)
    fallback = compilation_failure(hugr_to_qir, package)
    outside = source.rename(tmp_path / source.name)
    source.symlink_to(outside)
    assert compilation_failure(hugr_to_qir, package, source_roots=[root]) == fallback


def test_default_optimization_warning(tmp_path: Path) -> None:
    package = _wrapper(UNSUPPORTED / "panic-unconditional.py").compile(debug_mode=True)
    message = compilation_failure(hugr_to_qir, package)
    assert "The program will panic at runtime" in message
    assert "Required input is missing" in message
    assert GUPPY_SOURCE_WARNING in message
    assert "`with_minimal_opt()`" in message
    binary = tmp_path / "test.hugr"
    binary.write_bytes(package.to_bytes())
    assert _cli_failure(binary) == f"Error: {message}\n"


def test_source_diagnostic_preserves_compiler_context() -> None:
    entry = _entrypoint(UNSUPPORTED / "rng-random-advance.py")
    with pytest.raises(ValueError, match="Unsupported random operation") as error:
        guppy_to_qir_str(entry, debug_mode=True)
    assert "r.random_advance" in str(error.value)
    assert "Failed to emit LLVM" not in str(error.value)
    cause = error.value.__cause__
    assert cause is not None
    assert "Failed to emit LLVM for function" in str(cause.__cause__)


def test_nested_library_error_points_to_the_user_expression() -> None:
    entry = _wrapper(UNSUPPORTED / "runtime-divisor.py")
    message = compilation_failure(guppy_to_qir_str, entry, debug_mode=True)
    assert "require a constant divisor" in message
    assert "shot // random" in message


def test_debug_mode_omits_location_for_merged_panics() -> None:
    @guppy
    @no_type_check
    def merged_panics() -> None:
        q = qubit()
        h(q)
        bit = measure(q).read()
        output("bit", bit)
        if bit:
            panic("same panic")
        else:
            panic("same panic")

    assert compilation_failure(guppy_to_qir_str, merged_panics, debug_mode=True) == (
        "HUGR-QIR compilation failed: The program will panic at runtime\n\n"
        '  Code can panic with message: "same panic"'
    )


def test_panic_omits_call_site_when_multiple_calls_share_the_panic_location(
    tmp_path: Path,
) -> None:
    source = _copy_example(
        tmp_path,
        "illegal-hidden-borrow",
        replace=(
            "    apply_subscript(qbs, 0)\n",
            "    apply_subscript(qbs, 1)\n    apply_subscript(qbs, 0)\n",
        ),
    )
    entrypoint = _entrypoint(source)

    diagnostic = compilation_failure(guppy_to_qir_str, entrypoint, debug_mode=True)
    assert "The program will panic at runtime" in diagnostic
    assert 'Panics with error: "Array element is already borrowed"' in diagnostic
    assert "Call leading to the reported panic." not in diagnostic


def test_debug_mode_locates_duplicate_output_after_unrolling() -> None:
    @guppy
    @no_type_check
    def repeated_output() -> None:
        for _ in range(2):
            output("repeated", measure(qubit()).read())

    message = compilation_failure(guppy_to_qir_str, repeated_output, debug_mode=True)
    assert 'Output tag "repeated" is repeated after optimization' in message
    assert message.count(f"\n  --> {__file__}:") == 1


def test_custom_unroll_limit() -> None:
    example = FEATURES / "supported/unrollable-loops.py"
    entry = _entrypoint(example)
    normal = compilation_failure(guppy_to_qir_str, entry, max_loop_unroll=2)
    debug = compilation_failure(
        guppy_to_qir_str, entry, debug_mode=True, max_loop_unroll=2
    )
    assert "limit of 2" in normal
    assert "limit of 2" in debug
    assert "`debug_mode=True`" in normal
    assert "`debug_mode=True`" not in debug
    assert str(example) not in normal
    assert f"  --> {example}:" in debug
    branch, exit_condition = debug.split("17 |         if i == 0:")
    assert "13 |         if i % 2 == 0:" in branch
    assert "^ Branch condition." in branch
    assert "^ Loop exit condition." in exit_condition


def test_loop_inside_recursive_function(tmp_path: Path) -> None:
    source = _copy_example(
        tmp_path,
        "complex-recursion",
        replace=("    x(q)", "    while measure(qubit()).read():\n        x(q)"),
    )
    message = compilation_failure(
        guppy_to_qir_str, _entrypoint(source), debug_mode=True
    )
    assert "The compiler could not unroll a loop." in message
    assert "while measure(qubit()).read():" in message
    assert "^ Loop exit condition." in message
    assert "Call cycle" not in message


def test_loop_calling_bounded_recursion() -> None:
    example = FEATURES / "supported/simple-recursion.py"
    recursive_func = load_py_module_from_path("bounded", str(example)).recursive_func

    @guppy
    @no_type_check
    def coin() -> bool:
        return measure(qubit()).read()

    @guppy
    @no_type_check
    def main() -> None:
        q = qubit()
        while coin():
            recursive_func(q, 0)
        output("q", measure(q).read())

    message = compilation_failure(guppy_to_qir_str, main, debug_mode=True)
    assert "The compiler could not unroll a loop." in message
    assert "while coin():" in message
    assert "^ Loop exit condition." in message
    assert "Call cycle" not in message


def test_recursion_condition_in_standard_library() -> None:
    @guppy
    @no_type_check
    def repeat(q: qubit, theta: angle, target: angle) -> None:
        h(q)
        if theta == target:
            return None
        return repeat(q, theta + angle(1.0), target)

    @guppy
    @no_type_check
    def main() -> None:
        q = qubit()
        repeat(q, angle(0.0), angle(float(get_current_shot())))
        output("q", measure(q).read())

    message = compilation_failure(guppy_to_qir_str, main, debug_mode=True)
    assert "if theta == target:" in message
    assert "^ Recursion condition." in message
    assert "Guppy standard library" not in message


def test_long_call_cycle_limits_excerpts(tmp_path: Path) -> None:
    source = _copy_example(
        tmp_path,
        "cyclic-call-graph",
        replace=(
            "    c(q)",
            (
                "    e(q)\n\n"
                "@guppy\ndef e(q: qubit) -> None:\n    f(q)\n\n"
                "@guppy\ndef f(q: qubit) -> None:\n    c(q)"
            ),
        ),
    )
    message = compilation_failure(
        guppy_to_qir_str, _entrypoint(source), debug_mode=True
    )
    assert "a → b → d → … → f → c → a" in message
    assert message.count(" calls ") == 4  # noqa: PLR2004
