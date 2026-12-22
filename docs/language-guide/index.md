# Guppy for System Model H2

The current focus of `hugr-qir` is to let Guppy programs target Quantinuum's System Model H2. At a high level, `hugr-qir` takes a HUGR package and converts it to H2 compatible QIR when possible.

Due to hardware restrictions, not all Guppy code can be run on H2, but support for most features is available. This section summarizes the current limitations to keep in mind when writing programs for H2 targets.

- Start with the [Support matrix](support-matrix.md) for a quick feature-level overview.
- Read [Integers](integers.md) before using signed values or large integers.
- Use [Collections and structs](collections-and-structs.md) when you need the current rules around arrays, tuples, and structs.
- See [Result recording](result-recording.md) for scalar and array result encodings.
- See [WebAssembly (Wasm)](wasm.md) to call Wasm exports from a Guppy program.
- Use [Debugging H2 compilation errors](debugging.md) to see source locations in compiler diagnostics.
- Explore [Guppy Examples](../examples/index.md) for complete circuits, language features, and runtime features.

## Main flow

1. Write Guppy program
2. Convert to QIR with `hugr-qir`.
3. Submit to the device with qnexus
4. Download results as qsysresult with qnexus via download_h2_qsysresult

See the [Python API](../python-api.md) for the conversion functions.

```{toctree}
:maxdepth: 1

support-matrix
integers
collections-and-structs
result-recording
debugging
../examples/index
```
