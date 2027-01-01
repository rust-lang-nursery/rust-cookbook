# Science

**Linear Algebra**

| Recipe                                                                         | Crates                                                          | Categories                                                                      |
| ------------------------------------------------------------------------------ | --------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| [Adding matrices][add-matrices]                                                | [![ndarray-badge]][ndarray]                                     | [![cat-science-badge]][cat-science]                                             |
| [Multiplying matrices][multiply-matrices]                                      | [![ndarray-badge]][ndarray]                                     | [![cat-science-badge]][cat-science]                                             |
| [Multiply a scalar with a vector with a matrix][multiply-scalar-vector-matrix] | [![ndarray-badge]][ndarray]                                     | [![cat-science-badge]][cat-science]                                             |
| [Vector comparison][ex-vector-comparison]                                      | [![ndarray-badge]][ndarray]                                     | [![cat-science-badge]][cat-science]                                             |
| [Vector Norm][vector-norm]                                                     | [![ndarray-badge]][ndarray]                                     | [![cat-science-badge]][cat-science]                                             |
| [Apply activation functions][activation-functions]                             | [![std-badge]][std] [![ndarray-badge]][ndarray]                 | [![cat-science-badge]][cat-science]                                             |
| [Invert matrix][invert-matrix]                                                 | [![nalgebra-badge]][nalgebra]                                   | [![cat-science-badge]][cat-science] [![cat-mathematics-badge]][cat-mathematics] |
| [(De)-Serialize a Matrix][ex-de-serialize-a-matrix]                            | [![nalgebra-badge]][nalgebra] [![serde-json-badge]][serde-json] | [![cat-science-badge]][cat-science]                                             |

**Trigonometry**

| Recipe                                                         | Crates              | Categories                          |
| -------------------------------------------------------------- | ------------------- | ----------------------------------- |
| [Calculating the side length of a triangle][side-length]       | [![std-badge]][std] | [![cat-science-badge]][cat-science] |
| [Verifying tan is equal to sin divided by cos][tan-sin-cos]    | [![std-badge]][std] | [![cat-science-badge]][cat-science] |
| [Distance between two points on the Earth][latitude-longitude] | [![std-badge]][std] | [![cat-science-badge]][cat-science] |

**Complex Numbers**

| Recipe                                                              | Crates              | Categories                          |
| ------------------------------------------------------------------- | ------------------- | ----------------------------------- |
| [Creating complex numbers][create-complex]                          | [![num-badge]][num] | [![cat-science-badge]][cat-science] |
| [Adding complex numbers][add-complex]                               | [![num-badge]][num] | [![cat-science-badge]][cat-science] |
| [Mathematical functions on complex numbers][mathematical-functions] | [![num-badge]][num] | [![cat-science-badge]][cat-science] |

**Statistics and Miscellaneous**

| Recipe                                                   | Crates                                | Categories                          |
| -------------------------------------------------------- | ------------------------------------- | ----------------------------------- |
| [Measures of central tendency][ex-central-tendency]      | [![std-badge]][std]                   | [![cat-science-badge]][cat-science] |
| [Computing standard deviation][ex-standard-deviation]    | [![std-badge]][std]                   | [![cat-science-badge]][cat-science] |
| [Big integers][big-integers]                             | [![num-badge]][num]                   | [![cat-science-badge]][cat-science] |
| [Balance a budget with fixed-precision decimals][budget] | [![rust-decimal-badge]][rust-decimal] | [![cat-science-badge]][cat-science] |

[vector-norm]: science/mathematics/linear_algebra.html#vector-norm
[activation-functions]: science/mathematics/linear_algebra.html#apply-activation-functions
[add-matrices]: science/mathematics/linear_algebra.html#adding-matrices
[multiply-matrices]: science/mathematics/linear_algebra.html#multiplying-matrices
[multiply-scalar-vector-matrix]: science/mathematics/linear_algebra.html#multiply-a-scalar-with-a-vector-with-a-matrix
[invert-matrix]: science/mathematics/linear_algebra.html#invert-matrix
[side-length]: science/mathematics/trigonometry.html#calculating-the-side-length-of-a-triangle
[tan-sin-cos]: science/mathematics/trigonometry.html#verifying-tan-is-equal-to-sin-divided-by-cos
[latitude-longitude]: science/mathematics/trigonometry.html#distance-between-two-points-on-the-earth
[create-complex]: science/mathematics/complex_numbers.html#creating-complex-numbers
[add-complex]: science/mathematics/complex_numbers.html#adding-complex-numbers
[mathematical-functions]: science/mathematics/complex_numbers.html#mathematical-functions
[ex-central-tendency]: science/mathematics/statistics.html#measures-of-central-tendency
[ex-standard-deviation]: science/mathematics/statistics.html#standard-deviation
[ex-de-serialize-a-matrix]: science/mathematics/linear_algebra.html#de-serialize-a-matrix
[ex-vector-comparison]: science/mathematics/linear_algebra.html#vector-comparison
[big-integers]: science/mathematics/miscellaneous.html#big-integers
[budget]: science/mathematics/miscellaneous.html#balance-a-budget-with-fixed-precision-decimals

{{#include links.md}}
