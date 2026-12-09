# Changelog

## [0.4.2](https://github.com/Quantinuum/hugr-qir/compare/hugr-qir-v0.4.1...hugr-qir-v0.4.2) (2026-12-09)


### Bug Fixes

* align HUGR and TKET dependency updates ([#476](https://github.com/Quantinuum/hugr-qir/issues/476)) ([cc3086d](https://github.com/Quantinuum/hugr-qir/commit/cc3086d055146876175e016b41ca255d6972318a))
* lower result pointer selects/phis ([#465](https://github.com/Quantinuum/hugr-qir/issues/465)) ([a9305b9](https://github.com/Quantinuum/hugr-qir/commit/a9305b90305f8d7d8c46cc0a27d595bd7f90dd24))

### v0.4.1

- Lower integer powers to loop-free binary exponentiation with wrapping
  multiplication. Runtime exponents no longer require loop unrolling.
- Remove unused instructions, declarations, and private static-array globals
  from emitted QIR.
- Add Guppy examples for wrapping integer powers and shot-dependent exponents.

### v0.4.0

- Replace "H-series" naming with "System Model H2" or "H2".
  - Rename `hugr_qir.h_series_helpers` to `hugr_qir.h2_helpers`; the old import
    path remains available and emits a `DeprecationWarning`.
  - Redirect published `guppy-for-h-series/` documentation URLs to `guppy-for-h2/`.
  - Compilation error messages now use "H2"; update any matching on the old text.
- BREAKING: align allowed output use with what H2 can support
  - No conditional output or output-free programs
- BREAKING: don't allow measurement-free programs (fails lower compilation)


### v0.3.0

- add best-effort support for guppy arrays
- add support for barrier
- add support for output of bool and int arrays
- add type info to qir result tags
- update to tket 0.22
- update to hugr 0.30
- update to tket-qsystem 0.29
- add backendresult_to_qsysresult to support qsysresult generation
- update quantinuum-qircheck version requirement to 0.9.0

### v0.2.0

- update to guppylang v1.0.1
- drop support for python 3.10 and 3.11
- update to hugr 0.29
- update to tket 0.21
- update to tket-qsystem 0.27
- update docs
- update LLVM version to 21.1
- update to hugr 0.27
- update quantinuum-qircheck version requirement to 0.8.0
- add support for sext in qir

### v0.1.2

- update CI workflows
- prune dead functions before inlining

### v0.1.1

- update documentation

### v0.1.0

- add documentation
- add module globals @gen_name = "hugr-qir" and @gen_version = "<current_version>" to signify to downstream users that hugr-qir with that version was used to generate the qir
- update hugr python version to >= 0.15.4
- update guppylang version to ~= 0.21.11

### v0.0.27

- don't generate qir basic blocks with purely numerical names

### v0.0.26

- clean up generation of phi and select operations containing floats
- use profile compatible function names for qir read_result calls
- update quantinuum-qircheck version to 0.7.0

### v0.0.25

- clean up generation of phi and select operations containing qubits
- update guppylang version requirement to 0.21.11

### v0.0.24

- update quantinuum-qircheck version requirement to 0.5.0
- pin guppy version to 0.21.9

### v0.0.22

- add to_qir_str()
- add to_qir_bytes()
- update hugr version requirement to  0.15.4
- update guppylang version requirement to 0.21.9

### v0.0.20

- update llvmlite version requirement to 0.44.0

### v0.0.19

- add support for get_current_shot

### v0.0.18

- update github links
- fix lowering of discard/QFree for quantinuum-hardware targets

### v0.0.17

- fix error messages
- support more complicated guppy if/elif statements

### v0.0.16

- update hugr rust version requirement 0.24.2

### v0.0.15

- update hugr version requirement 0.14.0

### v0.0.14

- update guppylang version requirement 0.21.5
- update dependency version requirements

### v0.0.12

- add conversion of RNG functions

### v0.0.11

- add options for compilation target and optimization level
- configure output format using output_format option and remove 'emit_text' toggle

### v0.0.10

- fix issues with function names

### v0.0.9

- fix issues with windows wheels

### v0.0.8

- update guppylang version requirement 0.21.0
- update hugr version requirement 0.13.0
- update quantinuum-qircheck version requirement to 0.3.0

### v0.0.7

- expose option to validate input hugr
- update guppylang version requirement 0.20.0
- update hugr version requirement 0.12.2

### v0.0.5

- update hugr_to_qir to take ModulePointer and bytes for conversion

### v0.0.4

- update guppylang version requirement 0.19.1

### v0.0.3

- update quantinuum-qircheck version requirement to 0.2.0

### v0.0.1

- add hugr_to_qir conversion function
