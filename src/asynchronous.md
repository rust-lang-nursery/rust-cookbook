# Asynchronous

**Runtime**

| Recipe                                    | Crates                  | Categories                                    |
| ----------------------------------------- | ----------------------- | --------------------------------------------- |
| [Tokio Runtime][ex-tokio-macro]           | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Macro][ex-macro]                         | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Tokio Runtime Builder][ex-tokio-builder] | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |

**File IO**

| Recipe                                             | Crates                  | Categories                                    |
| -------------------------------------------------- | ----------------------- | --------------------------------------------- |
| [Create Files Operations][ex-fs-create]            | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Read Files Operations][ex-fs-read]                | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Write Files Operations][ex-fs-write]              | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Remove Files Operations][ex-fs-remove]            | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [AsyncRead and AsyncWrite traits][ex-fs-rw-traits] | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |

**Coordinating Tasks**

| Recipe                                     | Crates                  | Categories                                    |
| ------------------------------------------ | ----------------------- | --------------------------------------------- |
| [Task Timeouts][ex-timeout]                | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Bounded channels][ex-channel-bounded]     | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Unbounded channels][ex-channel-unbounded] | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [First-to-complete][ex-ftc]                | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Ctrl-C][ex-ctrl-c]                        | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |
| [Join Sets][ex-join-set]                   | [![tokio-badge]][tokio] | [![cat-asynchronous-badge]][cat-asynchronous] |

[ex-tokio-macro]: asynchronous/rt.html#async-runtime
[ex-tokio-builder]: asynchronous/rt.html#builder-approach
[ex-fs]: asynchronous/fs.html
[ex-fs-create]: asynchronous/fs.html#create-files-and-directories
[ex-fs-read]: asynchronous/fs.html#read-files
[ex-fs-write]: asynchronous/fs.html#write-files
[ex-fs-remove]: asynchronous/fs.html#remove-files-and-directories
[ex-fs-rw-traits]: asynchronous/fs.html#asyncread-and-asyncwrite
[ex-channel]: asynchronous/channel.html
[ex-channel-bounded]: asynchronous/channel.html#bounded-channels
[ex-channel-unbounded]: asynchronous/channel.html#unbounded-channels
[ex-ftc]: asynchronous/ftc.html
[ex-timeout]: asynchronous/timeout.html
[ex-join-set]: asynchronous/join.html#join-sets
[ex-ctrl-c]: asynchronous/ftc.html#ctrl-c
[ex-macro]: asynchronous/rt.html#macro

{{#include links.md}}
