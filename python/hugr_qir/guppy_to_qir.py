from collections.abc import Callable
from pathlib import Path

from guppylang.defs import GuppyFunctionDefinition
from hugr.debug_info import DICompileUnit, DISubprogram
from hugr.metadata import HugrDebugInfo
from hugr.package import Package

from ._hugr_qir import max_loop_unroll_default
from .hugr_to_qir import to_qir_bytes, to_qir_str


def _compile_entrypoint(
    entrypoint: Callable, *, debug_mode: bool
) -> tuple[Package, list[Path]]:
    if not hasattr(entrypoint, "compile"):
        message = "Provided value for entrypoint is not a Guppy entrypoint"
        raise ValueError(message)

    assert isinstance(entrypoint, GuppyFunctionDefinition)  # noqa: S101
    if not debug_mode:
        return entrypoint.compile(), []

    package = entrypoint.with_minimal_opt().compile(debug_mode=True)
    roots = set()
    for module in package.modules:
        metadata = module[module.module_root].metadata
        metadata["hugr-qir.guppy_minimal_opt"] = True
        unit = metadata.get(HugrDebugInfo)
        if not isinstance(unit, DICompileUnit):
            continue
        for node in module.children(module.module_root):
            record = module[node].metadata.get(HugrDebugInfo)
            if not isinstance(record, DISubprogram):
                continue
            if 0 <= record.file < len(unit.file_table):
                path = Path(unit.file_table[record.file])
                if path.is_absolute():
                    roots.add(path.parent)
    return package, sorted(roots)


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
    package, roots = _compile_entrypoint(entrypoint, debug_mode=debug_mode)
    return to_qir_bytes(
        package,
        source_roots=roots,
        validate_qir=validate_qir,
        max_loop_unroll=max_loop_unroll,
    )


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
    package, roots = _compile_entrypoint(entrypoint, debug_mode=debug_mode)
    return to_qir_str(
        package,
        source_roots=roots,
        validate_qir=validate_qir,
        max_loop_unroll=max_loop_unroll,
    )
