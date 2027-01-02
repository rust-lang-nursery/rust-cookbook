# Date and Time

**Duration and Calculation**

| Recipe                                                                          | Crates                | Categories                                                                                            |
| ------------------------------------------------------------------------------- | --------------------- | ----------------------------------------------------------------------------------------------------- |
| [Measure elapsed time][ex-measure-elapsed-time]                                 | [![std-badge]][std]   | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |
| [Deadline arithmetic with Duration][ex-deadline-arithmetic-std]                 | [![std-badge]][std]   | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |
| [Convert SystemTime to UNIX timestamp][ex-convert-to-unix-timestamp-std]        | [![std-badge]][std]   | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |
| [Benchmark a closure with Instant][ex-benchmark-closure]                        | [![std-badge]][std]   | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |
| [Perform checked date and time calculations with Duration][ex-checked-duration] | [![time-badge]][time] | [![cat-date-and-time-badge]][cat-date-and-time] [![cat-value-formatting-badge]][cat-value-formatting] |
| [Perform calendar arithmetic with Span][ex-calendar-span]                       | [![jiff-badge]][jiff] | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |

**Parsing and Displaying**

| Recipe                                                                         | Crates                | Categories                                                                                            |
| ------------------------------------------------------------------------------ | --------------------- | ----------------------------------------------------------------------------------------------------- |
| [Convert date to UNIX timestamp and vice versa][ex-convert-datetime-timestamp] | [![time-badge]][time] | [![cat-date-and-time-badge]][cat-date-and-time] [![cat-value-formatting-badge]][cat-value-formatting] |
| [Display formatted date and time][ex-format-datetime]                          | [![jiff-badge]][jiff] | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |
| [Parse a string into a date and time][ex-parse-datetime]                       | [![jiff-badge]][jiff] | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |
| [Parse and format a datetime with format descriptions][ex-format-description]  | [![time-badge]][time] | [![cat-date-and-time-badge]][cat-date-and-time] [![cat-value-formatting-badge]][cat-value-formatting] |
| [Parse and format a datetime with a time zone][ex-parse-format-timezone]       | [![jiff-badge]][jiff] | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |

**Time Zones**

| Recipe                                                       | Crates                | Categories                                                                                            |
| ------------------------------------------------------------ | --------------------- | ----------------------------------------------------------------------------------------------------- |
| [Examine the current time with a time zone][ex-now-timezone] | [![jiff-badge]][jiff] | [![cat-date-and-time-badge]][cat-date-and-time]                                                       |
| [Examine the current time with a UTC offset][ex-now-offset]  | [![time-badge]][time] | [![cat-date-and-time-badge]][cat-date-and-time] [![cat-value-formatting-badge]][cat-value-formatting] |

[ex-measure-elapsed-time]: datetime/duration.html#measure-the-elapsed-time-between-two-code-sections
[ex-deadline-arithmetic-std]: datetime/duration.html#deadline-arithmetic-with-instant
[ex-convert-to-unix-timestamp-std]: datetime/duration.html#convert-systemtime-to-unix-timestamp
[ex-benchmark-closure]: datetime/duration.html#benchmark-a-closure-with-instant
[ex-checked-duration]: datetime/duration.html#perform-checked-date-and-time-calculations-with-duration
[ex-calendar-span]: datetime/duration.html#perform-calendar-arithmetic-with-span
[ex-convert-datetime-timestamp]: datetime/parse.html#convert-date-to-unix-timestamp-and-vice-versa
[ex-format-datetime]: datetime/parse.html#display-formatted-date-and-time
[ex-parse-datetime]: datetime/parse.html#parse-a-string-into-a-date-and-time
[ex-format-description]: datetime/parse.html#parse-and-format-a-datetime-with-format-descriptions
[ex-parse-format-timezone]: datetime/parse.html#parse-and-format-a-datetime-with-a-time-zone
[ex-now-timezone]: datetime/timezone.html#examine-the-current-time-with-a-time-zone
[ex-now-offset]: datetime/timezone.html#examine-the-current-time-with-a-utc-offset

{{#include links.md}}
