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
    """
    Converts guppy entrypoint to qir bytes

    :param entrypoint: Guppy entrypoint function
    :type entrypoint: GuppyFunctionDefinition
    :param validate_qir: Whether to validate the created QIR
    :type validate_qir: bool
    :param max_loop_unroll: Maximum statically-known loop trip count to fully unroll
    :param debug_mode: Use minimal Guppy optimization and report source locations
        and available excerpts from user code for compilation errors
    :return: QIR corresponding to the HUGR input as bytes
    :rtype: bytes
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
    """
    Converts guppy entrypoint to qir str

    :param entrypoint: Guppy entrypoint function
    :type entrypoint: GuppyFunctionDefinition
    :param validate_qir: Whether to validate the created QIR
    :type validate_qir: bool
    :param max_loop_unroll: Maximum statically-known loop trip count to fully unroll
    :param debug_mode: Use minimal Guppy optimization and report source locations
        and available excerpts from user code for compilation errors
    :return: QIR corresponding to the HUGR input as a str
    :rtype: str
    """

    qir = hugr_to_qir(
        _compile_entrypoint(entrypoint, debug_mode=debug_mode),
        output_format=OutputFormat.LLVM_IR,
        validate_qir=validate_qir,
        max_loop_unroll=max_loop_unroll,
    )
    assert isinstance(qir, str)  # noqa: S101
    return qir
