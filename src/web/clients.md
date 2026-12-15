## Clients

| Recipe                                                                    | Crates                                                    | Categories                                                            |
| ------------------------------------------------------------------------- | --------------------------------------------------------- | --------------------------------------------------------------------- |
| [Make a HTTP GET request][ex-url-basic]                                   | [![reqwest-badge]][reqwest]                               | [![cat-net-badge]][cat-net]                                           |
| [Set custom headers and URL parameters for a REST request][ex-url-header] | [![reqwest-badge]][reqwest]                               | [![cat-net-badge]][cat-net]                                           |
| [Query the GitHub API][ex-rest-get]                                       | [![reqwest-badge]][reqwest] [![serde-badge]][serde]       | [![cat-net-badge]][cat-net] [![cat-encoding-badge]][cat-encoding]     |
| [Check if an API resource exists][ex-rest-head]                           | [![reqwest-badge]][reqwest]                               | [![cat-net-badge]][cat-net]                                           |
| [Create and delete Gist with GitHub API][ex-rest-post]                    | [![reqwest-badge]][reqwest] [![serde-badge]][serde]       | [![cat-net-badge]][cat-net] [![cat-encoding-badge]][cat-encoding]     |
| [Consume a paginated RESTful API][ex-paginated-api]                       | [![reqwest-badge]][reqwest] [![serde-badge]][serde]       | [![cat-net-badge]][cat-net] [![cat-encoding-badge]][cat-encoding]     |
| [Download a file to a temporary directory][ex-url-download]               | [![reqwest-badge]][reqwest] [![tempfile-badge]][tempfile] | [![cat-net-badge]][cat-net] [![cat-filesystem-badge]][cat-filesystem] |
| [Make a partial download with HTTP range headers][ex-progress-with-range] | [![reqwest-badge]][reqwest]                               | [![cat-net-badge]][cat-net]                                           |
| [POST a file to paste-rs][ex-file-post]                                   | [![reqwest-badge]][reqwest]                               | [![cat-net-badge]][cat-net]                                           |

[ex-url-basic]: clients/requests.html#make-a-http-get-request
[ex-url-header]: clients/requests.html#set-custom-headers-and-url-parameters-for-a-rest-request
[ex-rest-custom-params]: clients/requests.html#set-custom-headers-and-url-parameters-for-a-rest-request
[ex-rest-get]: clients/apis.html#query-the-github-api
[ex-rest-head]: clients/apis.html#check-if-an-api-resource-exists
[ex-rest-post]: clients/apis.html#create-and-delete-gist-with-github-api
[ex-paginated-api]: clients/apis.html#consume-a-paginated-restful-api
[ex-handle-rate-limited-api]: clients/apis.html#handle-a-rate-limited-api
[ex-url-download]: clients/download.html#download-a-file-to-a-temporary-directory
[ex-progress-with-range]: clients/download.html#make-a-partial-download-with-http-range-headers
[ex-file-post]: clients/download.html#post-a-file-to-paste-rs

{{#include ../links.md}}
