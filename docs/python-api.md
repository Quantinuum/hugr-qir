# Python API

(guppy-to-qir-helpers)=
## Compile Guppy to QIR

Pass a Guppy entry point to `guppy_to_qir_str` for LLVM IR text or
`guppy_to_qir_bytes` for LLVM bitcode. To include source locations in
compilation errors, pass `debug_mode=True`. See [Debugging H2 compilation
errors](language-guide/debugging.md) for examples.

```{eval-rst}
.. autofunction:: hugr_qir.guppy_to_qir.guppy_to_qir_str
.. autofunction:: hugr_qir.guppy_to_qir.guppy_to_qir_bytes
```

## Convert HUGR to QIR

### `hugr_to_qir`

```{eval-rst}
.. currentmodule:: hugr_qir.hugr_to_qir
.. autofunction:: hugr_to_qir
```

Example:

```python
from hugr_qir.hugr_to_qir import hugr_to_qir
from hugr_qir.output import OutputFormat

bitcode = hugr_to_qir(hugr_package, output_format=OutputFormat.BITCODE)
```

Key parameters:

- `hugr`: either a `hugr.package.Package` or serialized HUGR bytes
- `validate_qir`: run QIR validation after code generation
- `validate_hugr`: validate the input HUGR before and during compilation
- `target`: compilation target passed through to the Rust backend
- `opt_level`: LLVM optimization level
- `max_loop_unroll`: maximum static loop trip count to fully unroll (default: `800`)
- `output_format`: `LLVM_IR`, `BITCODE`, or `BASE64`
- `source_roots` lists trusted directories for diagnostic excerpts. The default is empty.
- `wasm_file`: optional path to the Wasm module used by the program. See [WebAssembly on H2](language-guide/wasm.md).


### HUGR convenience helpers

```{eval-rst}
.. currentmodule:: hugr_qir.hugr_to_qir
.. autofunction:: to_qir_str
.. autofunction:: to_qir_bytes
```

### Result conversion

```{eval-rst}
.. currentmodule:: hugr_qir.h2_helpers.results
.. autofunction:: backendresult_to_qsysresult
```


## Output formats

The output format enum lives in `python/hugr_qir/output.py`.

- `OutputFormat.LLVM_IR`
- `OutputFormat.BITCODE`
- `OutputFormat.BASE64`
