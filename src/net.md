# Networking

**TCP**

| Recipe                                                    | Crates              | Categories                  |
| --------------------------------------------------------- | ------------------- | --------------------------- |
| [Listen on unused port TCP/IP][ex-random-port-tcp]        | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [TCP echo server][ex-tcp-echo-server]                     | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [TCP client][ex-tcp-client]                               | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [TCP connect with a timeout][ex-tcp-connect-timeout]      | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Set a read timeout on a TCP stream][ex-tcp-read-timeout] | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Disable Nagle's algorithm][ex-tcp-nodelay]               | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Half-close a TCP connection][ex-tcp-half-close]          | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Non-blocking TCP accept][ex-tcp-non-blocking]            | [![std-badge]][std] | [![cat-net-badge]][cat-net] |

**UDP and Addresses**

| Recipe                                                     | Crates              | Categories                  |
| ---------------------------------------------------------- | ------------------- | --------------------------- |
| [Send and receive a UDP datagram][ex-udp-datagram]         | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Join a UDP multicast group][ex-udp-multicast]             | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Resolve a hostname to socket addresses][ex-addr-hostname] | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Classify an IP address][ex-addr-classify]                 | [![std-badge]][std] | [![cat-net-badge]][cat-net] |
| [Bind for both IPv4 and IPv6][ex-addr-dual-stack]          | [![std-badge]][std] | [![cat-net-badge]][cat-net] |

**Email**

| Recipe                                   | Crates                    | Categories                                                  |
| ---------------------------------------- | ------------------------- | ----------------------------------------------------------- |
| [Send an email over SMTP][ex-send-email] | [![lettre-badge]][lettre] | [![cat-net-badge]][cat-net] [![cat-email-badge]][cat-email] |

[ex-addr-classify]: net/addresses.html#classify-an-ip-address
[ex-addr-dual-stack]: net/addresses.html#bind-for-both-ipv4-and-ipv6
[ex-addr-hostname]: net/addresses.html#resolve-a-hostname-to-socket-addresses
[ex-random-port-tcp]: net/tcp.html#listen-on-unused-port-tcpip
[ex-send-email]: net/email.html#send-an-email-over-smtp
[ex-tcp-client]: net/tcp.html#tcp-client
[ex-tcp-connect-timeout]: net/tcp.html#tcp-connect-with-a-timeout
[ex-tcp-echo-server]: net/tcp.html#tcp-echo-server
[ex-tcp-half-close]: net/tcp.html#half-close-a-tcp-connection
[ex-tcp-nodelay]: net/tcp.html#disable-nagles-algorithm
[ex-tcp-non-blocking]: net/tcp.html#non-blocking-tcp-accept
[ex-tcp-read-timeout]: net/tcp.html#set-a-read-timeout-on-a-tcp-stream
[ex-udp-datagram]: net/udp.html#send-and-receive-a-udp-datagram
[ex-udp-multicast]: net/udp.html#join-a-udp-multicast-group

{{#include links.md}}
