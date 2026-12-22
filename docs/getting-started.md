# Getting Started

`hugr-qir` converts [HUGR](https://github.com/Quantinuum/hugr) packages into [QIR](https://github.com/qir-alliance/qir-spec), with both a Python interface and a CLI.

The primary goal of `hugr-qir` is to let users write programs in [Guppy](https://docs.quantinuum.com/guppy/), compile them through HUGR, and target backends that accept QIR as input.

In particular, this package is useful for targeting Quantinuum's System Model H2 from Guppy code.

## Installation

Install from PyPI:

```bash
pip install hugr-qir
```

Or install it as part of the quantinuum-nexus package via `pip install quantinuum-nexus~=26.2`.

## Python

The main Python entrypoint is `hugr_to_qir`.

```{literalinclude} ../examples/qnexus-test.py
    :language: python
    :linenos:
    :caption: Example with conversion and submission
```


This example shows the full flow:

1. define a Guppy program
2. compile it to a HUGR package with `main.compile()`
3. convert that HUGR package to QIR with `hugr_to_qir`
4. submit QIR via qnexus to the device
5. download results and convert it to a qsys result via `backendresult_to_qsysresult`

`hugr_to_qir` accepts either a `hugr.package.Package` or serialized HUGR bytes.
This example requests QIR bitcode as bytes.

To compile a Guppy entry point directly, use the {ref}`Guppy-to-QIR helpers <guppy-to-qir-helpers>`.
For source locations in compilation errors, see [Debugging H2 compilation errors](language-guide/debugging.md).

## Guppy and pytket side by side

Guppy and pytket can express the same circuit, but they use different
abstraction levels. Guppy programs are compiled through HUGR, while pytket
builds a circuit object directly:

::::{tab-set}
:::{tab-item} Guppy
```python
from guppylang import guppy, qubit
from guppylang.std.builtins import control, output
from guppylang.std.quantum import h, measure, x

@guppy
def main() -> None:
    q0 = qubit()
    q1 = qubit()
    h(q0)
    with control(q0):
        x(q1)
    output("q0", measure(q0).read())
    output("q1", measure(q1).read())
```
:::
:::{tab-item} pytket
```python
from pytket import Circuit

circuit = Circuit(2)
circuit.H(0)
circuit.CX(0, 1)
circuit.measure_all()
```
:::
::::

Both prepare and measure a Bell state. The pytket circuit can be submitted
through a pytket backend; the Guppy program can be compiled to HUGR and then
converted to QIR.

## Repeat until success: Guppy and H2 QIR

A measurement-controlled retry loop can be expressed directly in Guppy, for
example when targeting Helios. H2 QIR cannot contain an unbounded loop, so
`hugr-qir` needs a fixed retry budget and a loop it can fully expand. These
two examples use the same retry body:

::::{tab-set}
:::{tab-item} Guppy: unbounded retry
```{literalinclude} ../guppy_examples/repeat-until-success/unsupported/rus-unbounded.py
:language: python
```
:::
:::{tab-item} Guppy for H2 QIR: bounded retry
```{literalinclude} ../guppy_examples/repeat-until-success/supported/bounded-rus.py
:language: python
```
:::
::::

The bounded version expands `N = 10` retry steps at compile time. Each step
checks the previous success flag at runtime, so no further attempts are made
after success. It records `attempts`, `success`, and the final measured `q`
even when all attempts fail. Unlike the unbounded version, it can report
`success = False`.

To compile the bounded example from the repository root and write LLVM IR:

```python
from pathlib import Path
from runpy import run_path

from hugr_qir.hugr_to_qir import to_qir_str

example = run_path("guppy_examples/repeat-until-success/supported/bounded-rus.py")
qir = to_qir_str(example["main"].compile())
Path("bounded-rus.ll").write_text(qir, encoding="utf-8")
```

For another bounded implementation that reuses its ancillas, see
[Repeat-Until-Success](examples/bounded-rus.md). For H2 control-flow limits,
see [Control Flow and Recursion](language-guide/guppy-features/control-flow-and-recursion.md).

## CLI

The installed package also provides a CLI:

```bash
hugr-qir input.hugr
```

To write LLVM IR to a file:

```bash
hugr-qir input.hugr -f llvm-ir -o output.ll
```

To see the full set of options:

```bash
hugr-qir --help
```

## Guppy to HUGR

If you want to compile a Guppy program and feed it into `hugr-qir`, a simple pattern is:

```python
if __name__ == "__main__":
    import sys

    sys.stdout.buffer.write(main.compile().to_bytes())
```

Then:

```bash
python my_program.py > program.hugr
hugr-qir program.hugr -f llvm-ir
```

## Examples

See [Guppy examples](examples/index.md) for working programs.
