# Support Matrix

This matrix summarizes the Guppy features supported when targeting H2
systems with `hugr-qir`.

✅ = full support, *️⃣ = partial support, ❌ = unsupported

## Guppy features

| Feature                                                            | Support | Remarks                                                                                                      |
|--------------------------------------------------------------------|---------|--------------------------------------------------------------------------------------------------------------|
| `if` / `elif` / `else`                                             | ✅      |                                                                                                              |
| Measurement objects from `measure(q)`                              | ✅      | Read the classical value with `.read()`                                                                      |
| Scalar and array `output`                                          | *️⃣       | Supports unconditional, unrepeated output of booleans, signed and unsigned integers, and arrays of these types; see [Result recording](result-recording.md)                 |
| Angle values and arithmetic                                        | ✅      | Supported for gate parameters such as `rz`                                                                   |
| `measure_array` and `discard_array`                                | ✅      |                                                                                                              |
| `barrier`                                                          | ✅      | Accepts only individual qubits and qubit arrays                                                              |
| Function overloading                                               | ✅      |                                                                                                              |
| Generics (`type_var` / `nat_var`)                                  | ✅      | Fixed-size generic arrays follow the normal array rules                                                      |
| Function type annotations                                          | ✅      |                                                                                                              |
| First-class and higher-order functions                             | ✅      |                                                                                                              |
| Protocols                                                          | ✅      |                                                                                                              |
| Type aliases                                                       | ✅      | The expanded type must be supported                                                                          |
| `Option`, `Result`, and `Either`                                   | ✅      | Payload types must be supported                                                                              |
| `mem_swap`                                                         | ✅      |                                                                                                              |
| Dagger modifier                                                    | ✅      |                                                                                                              |
| Control modifier                                                   | ✅      |                                                                                                              |
| `get_current_shot`                                                 | ✅      |                                                                                                              |
| RNG: `__new__`, `discard`, `random_int/_bounded`                  | ✅      |                                                                                                              |
| RNG: `random_advance`                                             | ❌      |                                                                                                              |
| Recursive functions or loops within `@guppy.comptime`              | ✅      | As long as Guppy compilation succeeds                                                                        |
| Recursive functions or loops within `@guppy`                       | *️⃣       | Loops must have a fixed upper bound and be fully unrolled; the default limit is 800 iterations               |
| `Stack` and `Queue`                                                | *️⃣       | Fixed operation sequences are supported when their internal storage and control flow can be fully simplified |
| `PriorityQueue`                                                    | *️⃣       | Some fixed push/pop sequences compile with Guppylang 1.3.0 when the compiler can fully unroll the heap loops and eliminate potential panics. |
| `exit` and `panic`                                                 | ❌      | Early exit is unsupported on H2                                                                              |
| RNG: `shuffle`                                                     | ❌      | Its array accesses cannot be made static                                                                     |
| RNG: `random(_clifford)_angle`, `random_float`                     | ❌      | Dynamic floating-point values are unsupported on H2                                                          |
| WebAssembly (`@wasm_module` / `@wasm`)                              | *️⃣       | Supports one context. Bound functions accept `i32` parameters and return at most one `i32`. See [WebAssembly (Wasm) on H2](wasm.md). |

## Data types

| Data type | Support | Caveats                                                                               |
|-----------|---------|---------------------------------------------------------------------------------------|
| int/nat   | *️⃣ | [Restrictions on exponentiation, division, and modulo](integers.md) |
| float     | *️⃣ | May be used as a constant gate parameter; calculations and output are unsupported     |
| array     | *️⃣ | Fixed-size arrays are supported when element accesses can be made static              |
| bool      | ✅ |                                                                                       |
| struct    | ✅ |                                                                                       |
| tuple     | ✅ |                                                                                       |
| enum      | ✅ |                                                                                       |
| `Option`  | ✅ |                                                                                       |
| `Result`  | ✅ |                                                                                       |
| `Either`  | ✅ |                                                                                       |

See [Integers](integers.md), [Collections and structs](collections-and-structs.md),
and [Arrays](guppy-features/arrays.md) for the rules behind the partial entries.
