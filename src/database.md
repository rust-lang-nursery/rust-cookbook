# Database

**SQLite**

| Recipe                                               | Crates                        | Categories                            |
| ---------------------------------------------------- | ----------------------------- | ------------------------------------- |
| [Create a SQLite database][ex-sqlite-initialization] | [![rusqlite-badge]][rusqlite] | [![cat-database-badge]][cat-database] |
| [Insert and Query data][ex-sqlite-insert-select]     | [![rusqlite-badge]][rusqlite] | [![cat-database-badge]][cat-database] |
| [Using transactions][ex-using-transactions]          | [![rusqlite-badge]][rusqlite] | [![cat-database-badge]][cat-database] |

**Postgres**

| Recipe                                                            | Crates                        | Categories                            |
| ----------------------------------------------------------------- | ----------------------------- | ------------------------------------- |
| [Create tables in a Postgres database][ex-postgres-create-tables] | [![postgres-badge]][postgres] | [![cat-database-badge]][cat-database] |
| [Insert and Query data][ex-postgres-insert-query-data]            | [![postgres-badge]][postgres] | [![cat-database-badge]][cat-database] |
| [Aggregate data][ex-postgres-aggregate-data]                      | [![postgres-badge]][postgres] | [![cat-database-badge]][cat-database] |

**SQLx and SeaORM**

| Recipe                                                                      | Crates                                              | Categories                            |
| --------------------------------------------------------------------------- | --------------------------------------------------- | ------------------------------------- |
| [Connect to SQLite pool and simple query][ex-sqlx-sqlite-pool]              | [![sqlx-badge]][sqlx] [![tokio-badge]][tokio]       | [![cat-database-badge]][cat-database] |
| [Connect to Pg Pool and query typed rows][ex-sqlx-postgres-pool-typed-rows] | [![sqlx-badge]][sqlx] [![tokio-badge]][tokio]       | [![cat-database-badge]][cat-database] |
| [Compile-time checked queries][ex-sqlx-checked-queries]                     | [![sqlx-badge]][sqlx] [![tokio-badge]][tokio]       | [![cat-database-badge]][cat-database] |
| [Transactions in SQLx][ex-sqlx-transactions-sqlx]                           | [![sqlx-badge]][sqlx] [![tokio-badge]][tokio]       | [![cat-database-badge]][cat-database] |
| [Simple ORM pattern][ex-sea_orm-simple-orm]                                 | [![sea_orm-badge]][sea_orm] [![tokio-badge]][tokio] | [![cat-database-badge]][cat-database] |

[ex-sqlite-initialization]: database/sqlite.html#create-a-sqlite-database
[ex-sqlite-insert-select]: database/sqlite.html#insert-and-select-data
[ex-postgres-create-tables]: database/postgres.html#create-tables-in-a-postgres-database
[ex-postgres-insert-query-data]: database/postgres.html#insert-and-query-data
[ex-postgres-aggregate-data]: database/postgres.html#aggregate-data
[ex-sqlx-sqlite-pool]: database/sqlx.html#connect-to-sqlite-and-query-data
[ex-sqlx-postgres-pool-typed-rows]: database/sqlx.html#connect-to-postgres-and-query-typed-rows
[ex-sqlx-checked-queries]: database/sqlx.html#compile-time-checked-queries
[ex-sqlx-transactions-sqlx]: database/sqlx.html#transactions-with-sqlx
[ex-sea_orm-simple-orm]: database/sea_orm.html#create-query-and-update-rows-with-seaorm
[ex-using-transactions]: database/sqlite.html#using-transactions

{{#include links.md}}
