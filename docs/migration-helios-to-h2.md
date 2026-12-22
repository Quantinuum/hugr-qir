# Migrating Guppy programs from Helios to H2

This guide explains how to adapt a Guppy program that runs on Helios for
Quantinuum System Model H2 using `hugr-qir`.

A program can compile successfully to HUGR and still fail when converted to
QIR. For H2, programs need bounded loops, identifiable qubits for each
operation, and the same recorded results on every shot (run). The sections below
explain these requirements and show ways to adapt existing code. The tabs
compare examples that `hugr-qir` accepts and rejects.

[Getting Started](getting-started.md) covers installation and submission. The
[support matrix](language-guide/support-matrix.md) lists supported features.

## 1. Bounded retries and loops

The first example retries until a measurement indicates success. Because
`while True` has no limit, `hugr-qir` cannot convert it for H2.

The alternative is to set a maximum number of attempts and expand the retry
loop at compile time. The bounded example uses an ordinary `@guppy` function to
check for success during execution. After success, the remaining expanded
steps do no more quantum work. It records `attempts`, `success`, and `q`
after the loop. A program using this pattern should handle `success = False`,
which means all attempts failed.

::::::{tab-set}
::::{tab-item} Unsupported: unbounded retry
```{literalinclude} ../guppy_examples/repeat-until-success/unsupported/rus-unbounded.py
:language: python
:caption: guppy_examples/repeat-until-success/unsupported/rus-unbounded.py
```
::::
::::{tab-item} Supported: bounded retry
```{literalinclude} ../guppy_examples/repeat-until-success/supported/bounded-rus.py
:language: python
:caption: guppy_examples/repeat-until-success/supported/bounded-rus.py
```
::::
::::::

The {download}`flat unbounded example <../guppy_examples/repeat-until-success/unsupported/rus-flat-unbounded.py>`
and {download}`flat bounded example <../guppy_examples/repeat-until-success/supported/rus-flat-bounded.py>`
show a similar change. The flat bounded version reuses auxiliary qubits
(ancillas) with `measure_and_reset`. The versions count attempts differently:
the flat examples count *failed* attempts before success (or `N` if the bounded
version runs out of attempts); the bounded example above counts all attempts
*made*.

A loop whose length depends on a measurement also needs a fixed maximum.
This allows `hugr-qir` to expand the loop during compilation:

::::::{tab-set}
::::{tab-item} Unsupported: measurement-dependent loop
```{literalinclude} ../guppy_examples/guppy-features/unsupported/non-unrollable-loops.py
:language: python
:caption: guppy_examples/guppy-features/unsupported/non-unrollable-loops.py
```
::::
::::{tab-item} Supported: unrollable loop
```{literalinclude} ../guppy_examples/guppy-features/supported/unrollable-loops.py
:language: python
:caption: guppy_examples/guppy-features/supported/unrollable-loops.py
```
::::
::::::

A measurement can still trigger an early `break` when the loop has a fixed
maximum. The {download}`bounded array iteration example <../guppy_examples/guppy-features/supported/array-data-dependent-early-exit.py>`
shows this pattern.

Runtime `exit` and `panic` are not supported. For a recoverable early exit,
a program can record a status value and continue to a shared output point.
[Control flow and recursion](language-guide/guppy-features/control-flow-and-recursion.md)
describes recursion and loop expansion limits.

## 2. Identifiable qubits

Array and collection accesses used by quantum operations need to identify the
qubits involved. In the first example, a random number chooses one of four
qubits for `x`, so the converter cannot determine which qubit the operation uses.

Fixed indices or a finite set of branches that each select a known qubit can
make the access identifiable. The supported example uses a measurement to
choose between two known qubits.

::::::{tab-set}
::::{tab-item} Unsupported: unresolved runtime index
```{literalinclude} ../guppy_examples/guppy-features/unsupported/array-runtime-index.py
:language: python
:caption: guppy_examples/guppy-features/unsupported/array-runtime-index.py
```
::::
::::{tab-item} Supported: finite qubit selection
```{literalinclude} ../guppy_examples/guppy-features/supported/array-branch-selected-borrow.py
:language: python
:caption: guppy_examples/guppy-features/supported/array-branch-selected-borrow.py
```
::::
::::::

Fixed-size arrays can also be iterated over and passed to functions when the
compiler can identify each qubit access. The
[arrays guide](language-guide/guppy-features/arrays.md) has more details.

Collections follow the same principle. Fixed sequences of operations on `Stack`
and `Queue` can be simplified during compilation, but their
{download}`runtime-dependent state <../guppy_examples/guppy-features/unsupported/collections-stack-runtime-state.py>`
may require storage or addressing that H2 does not support. With Guppylang 1.3.0,
some fixed {ref}`priority queue push/pop sequences <priority-queues>`
compile when the compiler can fully unroll the heap loops and eliminate potential
panics.
Fixed-size arrays, tuples, structs, or individual variables can be alternatives
where practical.

## 3. Consistent results on every shot

`output` calls need to be outside conditional branches and retry loops. The
first example records a different tag in each branch, so it is not supported.
Instead, a program can choose the *value* inside the branch, then call `output`
once after the branch with a unique, nonempty tag.

The supported example records fixed-size arrays, using one output call per tag.

::::::{tab-set}
::::{tab-item} Unsupported: conditional output
```{literalinclude} ../guppy_examples/guppy-features/unsupported/branched-output.py
:language: python
:caption: guppy_examples/guppy-features/unsupported/branched-output.py
```
::::
::::{tab-item} Supported: fixed array output
```{literalinclude} ../guppy_examples/guppy-features/supported/result-arrays.py
:language: python
:caption: guppy_examples/guppy-features/supported/result-arrays.py
```
::::
::::::

Every shot must record the same tags and value shapes. For example, the
bounded retry program records its results whether it succeeds or runs out of
attempts.

A program must record at least one scalar value or array element and retain at
least one quantum measurement after optimization. The
[result recording guide](language-guide/result-recording.md) covers tag rules,
array output, and the supported `bool`, `int`, and `nat` values.

## 4. Arithmetic and hardware-specific operations

Where the algorithm allows it, a divisor calculated during execution can be
replaced with a positive constant known at compile time. The supported example
divides by `3`; the unsupported example chooses its divisor based on the current
shot.

::::::{tab-set}
::::{tab-item} Unsupported: runtime divisor
```{literalinclude} ../guppy_examples/guppy-features/unsupported/dynamic-unsigned-divisor.py
:language: python
:caption: guppy_examples/guppy-features/unsupported/dynamic-unsigned-divisor.py
```
::::
::::{tab-item} Supported: constant divisor
```{literalinclude} ../guppy_examples/guppy-features/supported/signed-integer-division.py
:language: python
:caption: guppy_examples/guppy-features/supported/signed-integer-division.py
```
::::
::::::

Signed exponents and integer overflow also have restrictions, described in
the [integers guide](language-guide/integers.md). Floating-point calculations
that depend on runtime values and floating-point output are not supported, but
constant floating-point values can be used as gate parameters.

The random number generator (RNG) module is only partially supported
on H2. The [support matrix](language-guide/support-matrix.md) lists
which are supported. For example, generating a bounded random integer is
supported, but advancing the RNG is not:

::::::{tab-set}
::::{tab-item} Unsupported: random advance
```{literalinclude} ../guppy_examples/guppy-features/unsupported/rng-random-advance.py
:language: python
:caption: guppy_examples/guppy-features/unsupported/rng-random-advance.py
```
::::
::::{tab-item} Supported: bounded random integer
```{literalinclude} ../guppy_examples/quantinuum-hardware-only/rng-quantum-rng-2.py
:language: python
:caption: guppy_examples/quantinuum-hardware-only/rng-quantum-rng-2.py
```
::::
::::::

The number of qubits also matters. The
{download}`57-qubit example <../guppy_examples/guppy-features/unsupported/more-than-56-qubits-on-quantinuum-hardware.py>`
is rejected because H2 supports up to 56 qubits.

## 5. Compiling the migrated program

The migrated Guppy program is first compiled to HUGR, then the HUGR package is
converted to QIR. For example, the following Python code checks the bounded
retry example when run from the repository root:

```python
from runpy import run_path

from hugr_qir.hugr_to_qir import to_qir_str

example = run_path("guppy_examples/repeat-until-success/supported/bounded-rus.py")
qir = to_qir_str(example["main"].compile())
```

For another program, the path and Guppy entry point can be changed accordingly.
Both Guppy compilation and QIR conversion need to succeed: some H2 restrictions
only become apparent during conversion.
See [Debugging H2 compilation errors](language-guide/debugging.md) to locate
those errors in your Guppy source.

The recorded tags and values should also be compared with those of the original
program. In particular, the comparison should cover what happens when retries
run out and how `attempts` is counted. The [CLI guide](cli.md) explains how to
convert a serialized HUGR file.
