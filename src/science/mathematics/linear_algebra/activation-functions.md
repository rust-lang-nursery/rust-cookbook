## Apply activation functions

[![std-badge]][std] [![ndarray-badge]][ndarray] [![cat-science-badge]][cat-science]

An activation function transforms the weighted input of a neuron. The first
five functions in this example operate on one `f64` at a time.

- The Heaviside step returns zero for negative inputs and one for positive
  inputs. This example defines the value at zero as one.
- The sigmoid maps inputs to values between zero and one. For negative `x`,
  multiplying the numerator and denominator of `1 / (1 + exp(-x))` by `exp(x)`
  gives `exp(x) / (1 + exp(x))`. Both branches call [`f64::exp`] with a
  nonpositive argument to avoid overflow.
- The hyperbolic tangent, [`f64::tanh`], maps inputs to values between −1 and 1.
- The rectified linear unit (ReLU) replaces negative inputs with zero.
  [`f64::max`] returns the other argument when one argument is `NaN`, so
  `relu(f64::NAN)` also returns zero.
- Leaky ReLU keeps a slope of `0.01` for negative inputs. For example, an
  input of `-2.0` produces `-0.02`.

Softmax converts a slice of finite scores into probabilities that sum to one.
Subtracting the largest score from every score scales all exponential weights
by the same factor, which cancels during normalization. The largest weight is
then `exp(0) = 1`, so no weight can overflow and the sum is at least one.
An empty slice produces an empty vector.

Each row of `hidden` represents one example. [`mapv`] applies ReLU to every
entry, then [`Array2::dot`] multiplies the result by the weight matrix. Iterating over
[`rows`] lets softmax normalize each example's scores independently.

```rust
{{#include ../../../../crates/science/linear_algebra/src/bin/activation_functions.rs::62 }}
```

[`f64::exp`]: https://doc.rust-lang.org/std/primitive.f64.html#method.exp
[`f64::tanh`]: https://doc.rust-lang.org/std/primitive.f64.html#method.tanh
[`f64::max`]: https://doc.rust-lang.org/std/primitive.f64.html#method.max
[`mapv`]: https://docs.rs/ndarray/*/ndarray/struct.ArrayBase.html#method.mapv
[`Array2::dot`]: https://docs.rs/ndarray/*/ndarray/struct.ArrayBase.html#method.dot-1
[`rows`]: https://docs.rs/ndarray/*/ndarray/struct.ArrayBase.html#method.rows

<!-- needs-no-features: ndarray -->
