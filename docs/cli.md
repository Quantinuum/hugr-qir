# Python CLI

The `hugr-qir` command line tool reads a HUGR package and emits QIR. Run `hugr-qir -h/--help` for more information.

To include Guppy source locations in compilation errors, generate the input
HUGR with debug information. See [Debugging H2 compilation
errors](language-guide/debugging.md).

```
The options of the CLI are:

Usage: hugr-qir [OPTIONS] HUGR_FILE

  Convert a HUGR file to QIR.

  Provide the name of the HUGR file as the first argument. Per default, QIR is
  emitted to stdout, but can be written to a file using the `-o` option.

Options:
  --validate-qir / --no-validate-qir
                                  Whether to validate the QIR output
                                  [default: validate-qir]
  --validate-hugr / --no-validate-hugr
                                  Whether to validate the input hugr before
                                  and after each internal pass  [default: no-
                                  validate-hugr]
  -t, --target [quantinuum-hardware|native]
                                  LLVM compile target  [default: quantinuum-
                                  hardware]
  -l, --opt-level [default|aggressive]
                                  LLVM optimization level  [default:
                                  aggressive]
  -f, --output-format [llvm-ir|bitcode|base64]
                                  Choice of output format  [default: llvm-ir]
  --max-loop-unroll INTEGER RANGE
                                  Maximum statically-known loop trip count to
                                  fully unroll  [default: 800; x>=1]
  -o, --output PATH               Name of output file (optional)
  -w, --wasm-file PATH            Name of wasm binary file to link against
                                  (optional)
  --source-root DIRECTORY         Trusted directory for diagnostic source
                                  excerpts. May be repeated.
  --version                       Show the version and exit.
  -h, --help                      Show this message and exit.
  ```
