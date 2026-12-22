# Control Flow and Recursion

H2 programs cannot contain loops. Loops and recursion are supported when
`hugr-qir` can fully expand them during compilation.

## Supported: `if` / `elif` / `else`

Source file: `guppy_examples/guppy-features/supported/guppy-if-elif-else.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/guppy-if-elif-else.py
:language: python
```

## Unsupported: `exit` / `panic`

Early exit using either `exit` or `panic` is unsupported on H2.

Source file: `guppy_examples/guppy-features/unsupported/early-exit.py`

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/early-exit.py
:language: python
:linenos:
```

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/early-exit.error
:language: text
:caption: Expected diagnostic for the early-exit example
```

Source file: `guppy_examples/guppy-features/unsupported/panic.py`

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/panic.py
:language: python
:linenos:
```

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/panic.error
:language: text
:caption: Expected diagnostic for the panic example
```

## Supported: unrollable loops

Source file: `guppy_examples/guppy-features/supported/unrollable-loops.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/unrollable-loops.py
:language: python
```

This loop has a fixed number of iterations, so `hugr-qir` can fully expand it.
The default maximum is 800 iterations and can be configured using
`max_loop_unroll` in Python or `--max-loop-unroll` on the command line.

For larger static loops, consider using `@guppy.comptime` so Guppy expands the
loop during compilation. This cannot be used when the loop itself depends on a
runtime value such as a measurement result.

## Unsupported: non-unrollable loops

Source file: `guppy_examples/guppy-features/unsupported/non-unrollable-loops.py`

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/non-unrollable-loops.py
:language: python
:linenos:
```

The number of iterations depends on measurement results, so the loop cannot be
fully expanded during compilation.

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/non-unrollable-loops.error
:language: text
:caption: Expected diagnostic with Guppy debug information
```

## Unsupported: runtime loop bounds

The current shot number is only available at runtime, so the compiler cannot
determine how many times to apply `h(q)`. Increasing `max_loop_unroll` cannot
resolve this error.

Source file: `guppy_examples/guppy-features/unsupported/runtime-bound-loop.py`

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/runtime-bound-loop.py
:language: python
:linenos:
```

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/runtime-bound-loop.error
:language: text
:caption: Expected diagnostic with Guppy debug information
```

## Supported: simple recursion

Source file: `guppy_examples/guppy-features/supported/simple-recursion.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/simple-recursion.py
:language: python
```

This recursive form has a fixed depth and can be fully expanded.

## Unsupported: complex recursion

Source file: `guppy_examples/guppy-features/unsupported/complex-recursion.py`

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/complex-recursion.py
:language: python
:linenos:
```

Here the recursive path depends on a measurement result, so it cannot be fully
expanded.

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/complex-recursion.error
:language: text
:caption: Expected diagnostic with Guppy debug information
```

## Supported: non-cyclic call graphs

Source file: `guppy_examples/guppy-features/supported/inline-noncyclic-call-graph.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/inline-noncyclic-call-graph.py
:language: python
```

## Unsupported: cyclic call graphs

Source file: `guppy_examples/guppy-features/unsupported/cyclic-call-graph.py`

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/cyclic-call-graph.py
:language: python
:linenos:
```

This example creates recursion across multiple Guppy functions that cannot be
fully expanded.

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/cyclic-call-graph.error
:language: text
:caption: Expected diagnostic with Guppy debug information
```
