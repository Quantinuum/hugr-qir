from collections.abc import Callable
from typing import no_type_check

import pytest
from guppylang import guppy, qubit
from guppylang.defs import GuppyFunctionDefinition
from guppylang.std.builtins import output
from guppylang.std.platform import panic
from guppylang.std.quantum import h, measure
from hugr_qir.guppy_to_qir import guppy_to_qir_bytes, guppy_to_qir_str
from hugr_qir.hugr_to_qir import hugr_to_qir
from hugr_qir.output import OutputFormat

from tests.hugr_generation import GUPPY_EXAMPLES_DIR, load_py_module_from_path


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
        guppy_source_scopes_preserved=debug_mode,
        output_format=OutputFormat.LLVM_IR,
    )
    assert isinstance(qir, str)
    return qir


@pytest.mark.parametrize(
    "convert", [guppy_to_qir_str, guppy_to_qir_bytes, _convert_precompiled_guppy]
)
@pytest.mark.parametrize(
    ("example_name", "message", "expression"),
    [
        ("panic-unconditional", "Program always panics", "panic("),
        ("panic-conditional-nat", "Program may panic", "nat(get_current_shot() - 5)"),
    ],
)
def test_debug_mode_reports_panic_in_another_file(
    convert: Callable, example_name: str, message: str, expression: str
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

    with pytest.raises(ValueError, match=message) as debug_error:
        convert(calls_helper, debug_mode=True)
    panic_line = next(
        line_no
        for line_no, line in enumerate(example.read_text().splitlines(), start=1)
        if expression in line
    )
    assert f"{example}:{panic_line}" in str(debug_error.value)
    assert "`debug_mode=True`" not in str(debug_error.value)


@pytest.mark.parametrize("as_bytes", [False, True])
def test_direct_hugr_uses_single_file_debug_locations(*, as_bytes: bool) -> None:
    @guppy
    @no_type_check
    def single_file_panic() -> None:
        output("q", measure(qubit()).read())
        panic("single file panic")

    package = single_file_panic.compile(debug_mode=True)
    with pytest.raises(ValueError, match="Program always panics") as error:
        hugr_to_qir(package.to_bytes() if as_bytes else package)
    assert f"{__file__}:" in str(error.value)
    assert "`debug_mode=True`" not in str(error.value)


def test_direct_hugr_omits_unverified_file_after_guppy_inlining() -> None:
    example = (
        GUPPY_EXAMPLES_DIR / "guppy-features" / "unsupported" / "panic-unconditional.py"
    ).resolve()
    panic_helper = load_py_module_from_path("guppy_panic_helper", str(example)).main

    @guppy
    def calls_helper() -> None:
        panic_helper()

    package = calls_helper.compile(debug_mode=True)
    with pytest.raises(
        ValueError,
        match=r"^Compilation failed: Program always panics: Required input is missing$",
    ):
        hugr_to_qir(package)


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

    with pytest.raises(
        ValueError, match=r"^Compilation failed: Program always panics: same panic$"
    ):
        guppy_to_qir_str(merged_panics, debug_mode=True)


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
        ValueError, match=r"duplicate output tag.*after optimization"
    ) as error:
        guppy_to_qir_str(repeated_output, debug_mode=True)
    assert str(error.value).count(f"{__file__}:") == 1


@pytest.mark.parametrize(
    ("example_path", "limit", "message", "expression"),
    [
        (
            "unsupported/tag-duplicates",
            800,
            "Duplicate result tag",
            'output("duplicated"',
        ),
        ("unsupported/runtime-divisor", 800, "divisor whose value", "shot // random"),
        (
            "unsupported/rng-random-advance",
            800,
            "Unsupported random operation",
            "r.random_advance",
        ),
        (
            "unsupported/non-qubit-barrier",
            800,
            "barriers cannot contain",
            "barrier(qbs, 9)",
        ),
        (
            "unsupported/non-unrollable-loops",
            800,
            "Loop cannot be unrolled",
            "if not measure",
        ),
        ("supported/unrollable-loops", 2, "exceeds the limit of 2", "if i % 2 == 0"),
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

    with pytest.raises(ValueError, match=message) as debug_error:
        guppy_to_qir_str(entrypoint, debug_mode=True, max_loop_unroll=limit)
    for line_no in lines:
        assert f"{example}:{line_no}" in str(debug_error.value)
