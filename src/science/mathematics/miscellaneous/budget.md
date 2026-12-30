## Balance a budget with fixed-precision decimals

[![rust-decimal-badge]][rust-decimal] [![cat-science-badge]][cat-science]

A budget balances when expenses add up to exactly the income. The
[`Decimal`] type from `rust_decimal` represents amounts in cents exactly.
The second argument to `Decimal::new` sets the number of decimal places,
so `Decimal::new(1245, 2)` represents 12.45.

```rust
{{#include ../../../../crates/science/decimal/src/bin/budget.rs::11 }}
```

[`Decimal`]: https://docs.rs/rust_decimal/*/rust_decimal/struct.Decimal.html
