## Apply activation functions

[![std-badge]][std] [![ndarray-badge]][ndarray] [![cat-science-badge]][cat-science]

An activation function transforms the weighted input of a neuron. The first
five functions in this example operate on one `f64` at a time.

- The Heaviside step returns zero for negative inputs and one for positive
  inputs. This example defines the value at zero as one. Because `NaN < 0.0`
  is false, `heaviside(f64::NAN)` also returns one, so check for `NaN` first
  if your inputs can contain it.
- The sigmoid maps inputs to values between zero and one. It uses one of two
  equivalent forms depending on the sign of `x`, so [`f64::exp`] never
  overflows.
- The hyperbolic tangent, [`f64::tanh`], maps inputs to values between −1 and 1.
- The rectified linear unit (ReLU) replaces negative inputs with zero.
  Calling `relu(f64::NAN)` also returns zero.
- Leaky ReLU keeps a slope of `0.01` for negative inputs. For example, an
  input of `-2.0` produces `-0.02`.

Softmax converts a slice of finite scores into probabilities that sum to one.
Subtracting the largest score first keeps [`f64::exp`] from overflowing and
does not change the result. An empty slice produces an empty vector.

`main` applies every function to the same `inputs` array, using [`mapv`] for
the elementwise functions and softmax for the whole array, so the outputs can
be compared side by side.

It then runs a small layer. Each row of `hidden` represents one example.
`output_probabilities` applies ReLU to every entry, multiplies the result by
`weights` with [`Array2::dot`], and iterates over [`rows`] so softmax
normalizes each example's scores independently.

```rust
{{#include ../../../../crates/science/linear_algebra/src/bin/activation_functions.rs::64 }}
```

[`Array2::dot`]: https://docs.rs/ndarray/*/ndarray/struct.ArrayBase.html#method.dot-1
[`f64::exp`]: https://doc.rust-lang.org/std/primitive.f64.html#method.exp
[`f64::tanh`]: https://doc.rust-lang.org/std/primitive.f64.html#method.tanh
[`mapv`]: https://docs.rs/ndarray/*/ndarray/struct.ArrayBase.html#method.mapv
[`rows`]: https://docs.rs/ndarray/*/ndarray/struct.ArrayBase.html#method.rows

<!-- needs-no-features: ndarray -->
