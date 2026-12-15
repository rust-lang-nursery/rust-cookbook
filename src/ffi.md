# Foreign Function Interface

| Recipe                                                                 | Crates                                        | Categories                                                                                                  |
| ---------------------------------------------------------------------- | --------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| [Call a C library function and report its error][ex-libc-errno]        | [![libc-badge]][libc]                         | [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings] [![cat-os-badge]][cat-os]                   |
| [Pass the program's arguments to C as `argc` and `argv`][ex-argc-argv] | [![std-badge]][std] [![cc-badge]][cc]         | [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]                                             |
| [Pass a Rust callback to C][ex-c-callback]                             | [![libc-badge]][libc]                         | [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]                                             |
| [Generate bindings from a C header][ex-bindgen]                        | [![bindgen-badge]][bindgen] [![cc-badge]][cc] | [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings]                                             |
| [Use a `-sys` crate for a system library][ex-sys-crate]                | [![libz-sys-badge]][libz-sys]                 | [![cat-external-ffi-bindings-badge]][cat-external-ffi-bindings] [![cat-compression-badge]][cat-compression] |
| [Export a Rust function to C][ex-export]                               | [![std-badge]][std]                           | [![cat-development-tools-badge]][cat-development-tools]                                                     |
| [Generate a C header with cbindgen][ex-cbindgen]                       | [![cbindgen-badge]][cbindgen]                 | [![cat-development-tools-badge]][cat-development-tools]                                                     |
| [Give C an opaque handle][ex-opaque-handle]                            | [![std-badge]][std]                           | [![cat-development-tools-badge]][cat-development-tools]                                                     |
| [Keep panics from crossing the boundary][ex-catch-panic]               | [![std-badge]][std]                           | [![cat-development-tools-badge]][cat-development-tools]                                                     |

[ex-argc-argv]: ffi/calling-c.html#pass-the-programs-arguments-to-c-as-argc-and-argv
[ex-bindgen]: ffi/calling-c.html#generate-bindings-from-a-c-header
[ex-c-callback]: ffi/calling-c.html#pass-a-rust-callback-to-c
[ex-catch-panic]: ffi/calling-rust.html#keep-panics-from-crossing-the-boundary
[ex-cbindgen]: ffi/calling-rust.html#generate-a-c-header-with-cbindgen
[ex-export]: ffi/calling-rust.html#export-a-rust-function-to-c
[ex-libc-errno]: ffi/calling-c.html#call-a-c-library-function-and-report-its-error
[ex-opaque-handle]: ffi/calling-rust.html#give-c-an-opaque-handle
[ex-sys-crate]: ffi/calling-c.html#use-a--sys-crate-for-a-system-library

{{#include links.md}}
