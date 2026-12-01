# WebAssembly (Wasm) on H2

Guppy programs can call functions exported by a Wasm module, for example to decode a syndrome during a quantum circuit. Pass the same `.wasm` file to Guppy when declaring the bindings and to `hugr-qir` when compiling the HUGR package.

## Declare the Guppy bindings

Decorate the class with `@wasm_module` and explicitly select `wasm_platform=WasmPlatform.H2`. Decorate each bound function with `@wasm` and match its parameter and result counts to the exported function. Each Wasm parameter and the optional single result must be `i32`. Annotate those values as `int` in Guppy. Use `None` for a function with no result.

Construct the decorated class with `MyWasm(nat(1))` to create the single supported Wasm context. Call its methods from the Guppy program and call `discard()` when finished. `guppylang.std.qsystem.spawn_wasm_contexts` is unsupported.

The compiler validates the export and its signature when a program references the function. Unused exports may have other signatures. A missing export error identifies the lookup target and includes the Wasm filename when available.

## Compile to QIR

With the Python API, pass the path using `wasm_file`. Here `main` is the Guppy entry point.

```python
from pathlib import Path

from hugr_qir.hugr_to_qir import hugr_to_qir
from hugr_qir.output import OutputFormat

wasm_file = Path("module.wasm")
qir = hugr_to_qir(main.compile(), wasm_file=wasm_file, output_format=OutputFormat.BITCODE)
Path("out.bc").write_bytes(qir)
```

With the CLI, pass `--wasm-file` alongside the HUGR package.

```bash
hugr-qir input.hugr --wasm-file module.wasm --output-format bitcode -o out.bc
```

(wasm-examples)=
## Examples

### Calling exported functions

This example calls two arithmetic functions exported by `wasm-quantum-1.wasm` and records their sum alongside a qubit measurement. {download}`Wasm module <../../guppy_examples/wasm/wasm-quantum-1.wasm>`

```{literalinclude} ../../guppy_examples/wasm/wasm-quantum-1.py
:language: python
```

### Surface-code decoder

The surface-code example measures syndromes on four ancilla qubits at a time and uses a Wasm decoder to compute corrections for nine data qubits. {download}`Guppy source <../../guppy_examples/wasm/surface_code.py>` · {download}`Wasm module <../../guppy_examples/wasm/surface_code.wasm>`

`Decoder913` binds the exports from `surface_code.wasm`, which lives beside the Guppy source file.

```{literalinclude} ../../guppy_examples/wasm/surface_code.py
:language: python
:start-at: @wasm_module
:end-at: def reset_pfu(self)
```

`readout_to_int` puts the bit at array index `i` into bit position `i`. Both helpers use `n = guppy.nat_var("n")` so Guppy can infer the array length from the call site.

```{literalinclude} ../../guppy_examples/wasm/surface_code.py
:language: python
:pyobject: readout_to_int
```

`pfu_to_readout` reads bit `i` from the decoder's correction mask with `(value >> i) & 1`.

```{literalinclude} ../../guppy_examples/wasm/surface_code.py
:language: python
:pyobject: pfu_to_readout
```

The entry point creates one decoder context, passes two packed four-bit X syndromes to `set_pfu_value` and `update_pfu`, then unpacks the low nine bits returned by `get_pfu`. It applies the correction, records the data-qubit measurements, and resets and discards the decoder context.

```{literalinclude} ../../guppy_examples/wasm/surface_code.py
:language: python
:pyobject: main
```

From the repository root, build the example with the bundled Wasm module.

```bash
python guppy_examples/generate_hugr guppy_examples/wasm/surface_code.py > surface_code.hugr
hugr-qir surface_code.hugr --wasm-file guppy_examples/wasm/surface_code.wasm \
  --output-format bitcode -o out.bc
```
