from collections.abc import Callable

from guppylang.defs import GuppyFunctionDefinition
from hugr.package import Package

from ._hugr_qir import max_loop_unroll_default
from .hugr_to_qir import hugr_to_qir
from .output import OutputFormat


def _compile_entrypoint(entrypoint: Callable, *, debug_mode: bool) -> Package:
    if not hasattr(entrypoint, "compile"):
        message = "Provided value for entrypoint is not a Guppy entrypoint"
        raise ValueError(message)

    assert isinstance(entrypoint, GuppyFunctionDefinition)  # noqa: S101
    if not debug_mode:
        return entrypoint.compile()

    package = entrypoint.with_minimal_opt().compile(debug_mode=True)
    for module in package.modules:
        module[module.module_root].metadata["hugr-qir.guppy_minimal_opt"] = True
    return package


def guppy_to_qir_bytes(
    entrypoint: Callable,
    *,
    validate_qir: bool = True,
    max_loop_unroll: int = max_loop_unroll_default(),
    debug_mode: bool = False,
) -> bytes:
    """Compile a Guppy entry point to QIR as LLVM bitcode.

    :param entrypoint: Guppy entry point decorated with ``@guppy``.
    :type entrypoint: GuppyFunctionDefinition
    :param validate_qir: Validate the generated QIR.
    :param max_loop_unroll: Maximum statically-known loop trip count to fully unroll.
    :param debug_mode: Compile Guppy with minimal optimization and debug information.
        HUGR-to-QIR errors can then include source locations and available excerpts.
    :return: QIR bitcode as bytes.
    :raises ValueError: If HUGR-to-QIR conversion or QIR validation fails.
    """
    qir = hugr_to_qir(
        _compile_entrypoint(entrypoint, debug_mode=debug_mode),
        output_format=OutputFormat.BITCODE,
        validate_qir=validate_qir,
        max_loop_unroll=max_loop_unroll,
    )
    assert isinstance(qir, bytes)  # noqa: S101
    return qir


def guppy_to_qir_str(
    entrypoint: Callable,
    *,
    validate_qir: bool = True,
    max_loop_unroll: int = max_loop_unroll_default(),
    debug_mode: bool = False,
) -> str:
    """Compile a Guppy entry point to QIR as LLVM IR text.

    :param entrypoint: Guppy entry point decorated with ``@guppy``.
    :type entrypoint: GuppyFunctionDefinition
    :param validate_qir: Validate the generated QIR.
    :param max_loop_unroll: Maximum statically-known loop trip count to fully unroll.
    :param debug_mode: Compile Guppy with minimal optimization and debug information.
        HUGR-to-QIR errors can then include source locations and available excerpts.
    :return: QIR as an LLVM IR string.
    :raises ValueError: If HUGR-to-QIR conversion or QIR validation fails.
    """

    qir = hugr_to_qir(
        _compile_entrypoint(entrypoint, debug_mode=debug_mode),
        output_format=OutputFormat.LLVM_IR,
        validate_qir=validate_qir,
        max_loop_unroll=max_loop_unroll,
    )
    assert isinstance(qir, str)  # noqa: S101
    return qir
