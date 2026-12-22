from collections.abc import Callable
from pathlib import Path
from typing import no_type_check

import pytest
from click.testing import CliRunner
from guppylang import guppy, qubit
from guppylang.defs import GuppyFunctionDefinition
from guppylang.std.builtins import output
from guppylang.std.platform import panic
from guppylang.std.quantum import h, measure
from hugr_qir.cli import hugr_qir
from hugr_qir.guppy_to_qir import guppy_to_qir_bytes, guppy_to_qir_str
from hugr_qir.hugr_to_qir import hugr_to_qir
from hugr_qir.output import OutputFormat

from tests.hugr_generation import GUPPY_EXAMPLES_DIR, load_py_module_from_path

GUPPY_SOURCE_WARNING = "Warning: Guppy source locations may be inaccurate"


@guppy
@no_type_check
def main() -> None:
    q0 = qubit()
    q1 = qubit()

    h(q0)
    h(q1)

    b0 = measure(q0).read()
    b1 = measure(q1).read()
    b2 = b0 ^ b1

    output("0", b2)


hugr_package = main.compile()
qir = hugr_to_qir(hugr_package, output_format=OutputFormat.LLVM_IR)

assert len(qir) > 10  # noqa: PLR2004


def _convert_precompiled_guppy(
    entrypoint: GuppyFunctionDefinition, *, debug_mode: bool = False
) -> str:
    package = (
        entrypoint.with_minimal_opt().compile(debug_mode=True)
        if debug_mode
        else entrypoint.compile()
    )
    qir = hugr_to_qir(
        package,
        output_format=OutputFormat.LLVM_IR,
        source_roots=[GUPPY_EXAMPLES_DIR.parent],
    )
    assert isinstance(qir, str)
    return qir


@pytest.mark.parametrize(
    "convert", [guppy_to_qir_str, guppy_to_qir_bytes, _convert_precompiled_guppy]
)
@pytest.mark.parametrize(
    ("example_name", "message", "expression", "panic_annotation"),
    [
        (
            "panic-unconditional",
            "The program will panic at runtime",
            "panic(",
            'Panics with error: "Required input is missing"',
        ),
        (
            "panic-conditional-nat",
            "The program may panic at runtime",
            "nat(get_current_shot() - 5)",
            'Can panic with message: "is_to_u called on negative value"',
        ),
    ],
)
def test_debug_mode_reports_panic_in_another_file(
    convert: Callable,
    example_name: str,
    message: str,
    expression: str,
    panic_annotation: str,
) -> None:
    example = (
        GUPPY_EXAMPLES_DIR / "guppy-features" / "unsupported" / f"{example_name}.py"
    ).resolve()
    panic_helper = load_py_module_from_path("guppy_panic_helper", str(example)).main

    @guppy
    def calls_helper() -> None:
        panic_helper()

    with pytest.raises(ValueError, match=message) as normal_error:
        convert(calls_helper)
    assert str(example) not in str(normal_error.value)
    assert "`debug_mode=True`" in str(normal_error.value)
    assert "\n\n  For source locations," in str(normal_error.value)
    assert "`entrypoint.with_minimal_opt().compile(debug_mode=True)`" in str(
        normal_error.value
    )

    with pytest.raises(ValueError, match=message) as debug_error:
        convert(calls_helper, debug_mode=True)
    panic_line = next(
        line_no
        for line_no, line in enumerate(example.read_text().splitlines(), start=1)
        if expression in line
    )
    assert f"{example}:{panic_line}" in str(debug_error.value)
    assert f"{panic_line} | {example.read_text().splitlines()[panic_line - 1]}" in str(
        debug_error.value
    )
    caller_excerpt = next(
        excerpt
        for excerpt in str(debug_error.value).split("\n  --> ")[1:]
        if excerpt.startswith(f"{__file__}:")
    )
    assert " |         panic_helper()\n" in caller_excerpt
    labels = " ".join(
        line.partition("|")[2].strip() for line in caller_excerpt.splitlines()
    )
    assert f"^ {panic_annotation}" in labels
    assert "`debug_mode=True`" not in str(debug_error.value)
    assert (GUPPY_SOURCE_WARNING in str(debug_error.value)) == (
        convert is _convert_precompiled_guppy
    )


@pytest.mark.parametrize("as_bytes", [False, True])
def test_direct_hugr_uses_single_file_debug_locations(*, as_bytes: bool) -> None:
    @guppy
    @no_type_check
    def single_file_panic() -> None:
        output("q", measure(qubit()).read())
        panic("single file panic")

    package = single_file_panic.compile(debug_mode=True)
    with pytest.raises(ValueError, match="The program will panic at runtime") as error:
        hugr_to_qir(package.to_bytes() if as_bytes else package)
    assert f"At {__file__}:" in str(error.value)
    assert "-->" not in str(error.value)
    assert "`debug_mode=True`" not in str(error.value)
    assert GUPPY_SOURCE_WARNING not in str(error.value)


def test_hugr_cli_falls_back_when_source_is_missing(tmp_path: Path) -> None:
    example = GUPPY_EXAMPLES_DIR / "guppy-features/unsupported/panic-unconditional.py"
    source = tmp_path / example.name
    source.write_text(example.read_text())
    entrypoint = load_py_module_from_path("guppy_cli_panic", str(source)).main
    package = entrypoint.with_minimal_opt().compile(debug_mode=True)
    binary = tmp_path / "test.hugr"
    binary.write_bytes(package.to_bytes())
    for options in ([], ["--source-root", str(GUPPY_EXAMPLES_DIR)]):
        result = CliRunner().invoke(hugr_qir, [str(binary), *options])
        assert result.exit_code == 1
        assert f"At {source}:11" in result.output
        assert "measure(qubit())" not in result.output

    args = [str(binary), "--source-root", str(tmp_path)]

    with_source = CliRunner().invoke(hugr_qir, args)
    assert with_source.exit_code == 1, with_source.output
    assert with_source.output.startswith(
        "Error: HUGR-QIR compilation failed: The program will panic at runtime\n"
    )
    expected_excerpt = (
        f"  --> {source}:11:5\n"
        "   |\n"
        '10 |     output("q", measure(qubit()).read())\n'
        '11 |     panic("Required input is missing")\n'
        '   |     ^ Panics with error: "Required input is missing"'
    )
    assert expected_excerpt in with_source.output

    source.unlink()
    without_source = CliRunner().invoke(hugr_qir, args)
    assert without_source.exit_code == 1, without_source.output
    assert (
        f'At {source}:11\n    Code can panic with message: "Required input is missing"'
        in (without_source.output)
    )
    assert "\n  --> " not in without_source.output


@pytest.mark.parametrize("use_cli", [False, True])
def test_reports_source_locations_with_default_guppy_optimization(
    tmp_path: Path, *, use_cli: bool
) -> None:
    example = (
        GUPPY_EXAMPLES_DIR / "guppy-features" / "unsupported" / "panic-unconditional.py"
    ).resolve()
    panic_helper = load_py_module_from_path("guppy_panic_helper", str(example)).main

    @guppy
    def calls_helper() -> None:
        panic_helper()

    package = calls_helper.compile(debug_mode=True)
    if use_cli:
        binary = tmp_path / "test.hugr"
        binary.write_bytes(package.to_bytes())
        result = CliRunner().invoke(hugr_qir, [str(binary)])
        assert result.exit_code == 1, result.output
        message = result.output
    else:
        with pytest.raises(
            ValueError, match="The program will panic at runtime"
        ) as error:
            hugr_to_qir(package)
        message = str(error.value)

    assert "HUGR-QIR compilation failed: The program will panic at runtime" in message
    assert "Required input is missing" in message
    assert GUPPY_SOURCE_WARNING in message
    assert "`with_minimal_opt()`" in message


def test_nested_library_error_points_to_the_user_expression() -> None:
    example = GUPPY_EXAMPLES_DIR / "guppy-features/unsupported/runtime-divisor.py"
    divide = load_py_module_from_path("guppy_divide", str(example.resolve())).main

    @guppy
    def wrapper() -> None:
        divide()

    with pytest.raises(ValueError, match="require a constant divisor") as error:
        guppy_to_qir_str(wrapper, debug_mode=True)
    assert "shot // random" in str(error.value)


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

    with pytest.raises(ValueError, match="The program will panic at runtime") as error:
        guppy_to_qir_str(merged_panics, debug_mode=True)
    assert str(error.value) == (
        "HUGR-QIR compilation failed: The program will panic at runtime\n\n"
        '  Code can panic with message: "same panic"'
    )


def test_panic_omits_call_site_when_multiple_calls_share_the_panic_location(
    tmp_path: Path,
) -> None:
    example = GUPPY_EXAMPLES_DIR / "guppy-features/unsupported/illegal-hidden-borrow.py"
    source = tmp_path / example.name
    source.write_text(
        example.read_text().replace(
            "    apply_subscript(qbs, 0)\n",
            "    apply_subscript(qbs, 1)\n    apply_subscript(qbs, 0)\n",
        )
    )
    entrypoint = load_py_module_from_path("guppy_borrow_call_sites", str(source)).main

    with pytest.raises(ValueError, match="The program will panic at runtime") as error:
        guppy_to_qir_str(entrypoint, debug_mode=True)
    diagnostic = str(error.value)
    assert 'Panics with error: "Array element is already borrowed"' in diagnostic
    assert "Call leading to the reported panic." not in diagnostic


def test_debug_mode_compiles_valid_qir() -> None:
    ir = guppy_to_qir_str(main, debug_mode=True)
    assert "!dbg" not in ir
    assert "!llvm.dbg.cu" not in ir


def test_debug_mode_locates_duplicate_output_after_unrolling() -> None:
    @guppy
    @no_type_check
    def repeated_output() -> None:
        for _ in range(2):
            output("repeated", measure(qubit()).read())

    with pytest.raises(
        ValueError, match=r'Output tag "repeated" is repeated after optimization'
    ) as error:
        guppy_to_qir_str(repeated_output, debug_mode=True)
    assert str(error.value).count(f"\n  --> {__file__}:") == 1


@pytest.mark.parametrize(
    ("example_path", "limit", "message", "expression"),
    [
        (
            "unsupported/tag-duplicates",
            800,
            "Output tags must be unique",
            'output("duplicated"',
        ),
        (
            "unsupported/runtime-divisor",
            800,
            "require a constant divisor",
            "shot // random",
        ),
        (
            "unsupported/rng-random-advance",
            800,
            "Unsupported random operation",
            "r.random_advance",
        ),
        (
            "unsupported/non-qubit-barrier",
            800,
            "H2 barriers accept only qubits",
            "barrier(qbs, 9)",
        ),
        (
            "unsupported/non-unrollable-loops",
            800,
            "The compiler could not unroll a loop or recursion cycle",
            "if not measure",
        ),
        ("supported/unrollable-loops", 2, "limit of 2", "if i % 2 == 0"),
    ],
)
def test_debug_mode_locates_compilation_errors(
    example_path: str, limit: int, message: str, expression: str
) -> None:
    example = (GUPPY_EXAMPLES_DIR / "guppy-features" / f"{example_path}.py").resolve()
    entrypoint = load_py_module_from_path("guppy_debug_diagnostic", str(example)).main
    lines = [
        line_no
        for line_no, line in enumerate(example.read_text().splitlines(), start=1)
        if expression in line
    ]
    assert lines

    with pytest.raises(ValueError, match=message) as normal_error:
        guppy_to_qir_str(entrypoint, max_loop_unroll=limit)
    assert str(example) not in str(normal_error.value)
    assert "`debug_mode=True`" in str(normal_error.value)

    with pytest.raises(ValueError, match=message) as debug_error:
        guppy_to_qir_str(entrypoint, debug_mode=True, max_loop_unroll=limit)
    assert "`debug_mode=True`" not in str(debug_error.value)
    for line_no in lines:
        assert f"{line_no} |" in str(debug_error.value)
    assert f"  --> {example}:" in str(debug_error.value)
