# Debugging H2 compilation errors

When `hugr-qir` rejects a Guppy program during HUGR-to-QIR compilation, Guppy
debug information can point to the source behind the error. Enable it when
compiling Guppy to HUGR.

## Compile a Guppy entry point in Python

Pass `debug_mode=True` to {py:func}`~hugr_qir.guppy_to_qir.guppy_to_qir_str`
for LLVM IR text or {py:func}`~hugr_qir.guppy_to_qir.guppy_to_qir_bytes` for LLVM
bitcode. Both helpers compile Guppy with minimal optimization in debug mode to
preserve source locations and call sites.

Run this example from the repository root to print a diagnostic for an array
element borrowed twice.

```python
from runpy import run_path

from hugr_qir.guppy_to_qir import guppy_to_qir_str

example = run_path("guppy_examples/guppy-features/unsupported/illegal-hidden-borrow.py")
try:
    guppy_to_qir_str(example["main"], debug_mode=True)
except ValueError as error:
    print(error)
```

```{literalinclude} ../../python/tests/snapshots/unsupported/debug/illegal-hidden-borrow.error
:language: text
```

In this example, calling `apply_subscript(qbs, 0)` sets `i` to zero, so both
arguments to `cx` borrow `qs[0]`. The diagnostic shows the borrow and the
call that leads to the panic.

## Compile HUGR separately or use the CLI

If you already have a Guppy entry point such as `main`, regenerate its HUGR with
`with_minimal_opt().compile(debug_mode=True)`. The Python API reads the debug
information from either a HUGR package or its serialized bytes. By default,
diagnostics show filenames and line numbers without opening local files.
To include excerpts, specify trusted directories in `source_roots` or repeat
`--source-root` on the CLI. Only include directories whose contents can safely
appear in error messages. These examples trust the current directory.

```python
from pathlib import Path

from hugr_qir.hugr_to_qir import to_qir_str

package = main.with_minimal_opt().compile(debug_mode=True)
qir = to_qir_str(package, source_roots=[Path.cwd()])
```

For the [CLI](../cli.md), write the package to a file.

```python
from pathlib import Path

package = main.with_minimal_opt().compile(debug_mode=True)
Path("program.hugr").write_bytes(package.to_bytes())
```

```bash
hugr-qir program.hugr --source-root . -f llvm-ir -o program.ll
```

Use minimal Guppy optimization to preserve attribution when the program calls
functions from several files. `hugr-qir` may warn about source accuracy when
it reads a multi-file HUGR package whose Guppy optimization settings are unknown.

## Read the diagnostic

- The heading identifies the HUGR-to-QIR stage and the reason it rejected the
  program. For runtime panics, it distinguishes a possible panic from a program
  that will panic.
- A caret points to the recorded column. When available, a caller annotation
  identifies the call that leads to the failure. Numbered references identify
  Guppy standard library origins by filename and line number.
- Source excerpts require readable files at the recorded paths on the machine
  running `hugr-qir`. If a file is unavailable, the diagnostic can still show
  its filename and line number.

Source locations depend on the debug records available for the failing
operation. Program-wide errors such as a missing measurement have no specific
source line. When Guppy debug information is missing and a source location
could help, the diagnostic suggests recompiling with debug mode enabled.
