// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef PORT_WIN_MACROS_H
#define PORT_WIN_MACROS_H
#define socket(d, t, p)            port_socket(d, t, p)
#define bind(f, a, n)              port_bind(f, a, n)
#define listen(f, b)               port_listen(f, b)
#define accept(f, a, n)            port_accept(f, a, n)
#define connect(f, a, n)           port_connect(f, a, n)
#define send(f, b, n, fl)          port_send(f, b, n, fl)
#define recv(f, b, n, fl)          port_recv(f, b, n, fl)
#define sendto(f, b, n, fl, a, an) port_sendto(f, b, n, fl, a, an)
#define recvfrom(f, b, n, fl, a, an) port_recvfrom(f, b, n, fl, a, an)
#define setsockopt(f, l, o, v, n)  port_setsockopt(f, l, o, v, n)
#define getsockopt(f, l, o, v, n)  port_getsockopt(f, l, o, v, n)
#define getsockname(f, a, n)       port_getsockname(f, a, n)
#define getpeername(f, a, n)       port_getpeername(f, a, n)
#define shutdown(f, h)             port_shutdown(f, h)
#define gethostname(s, n)          port_gethostname(s, n)
#define getaddrinfo(a, b, c, d)    port_getaddrinfo(a, b, c, d)
#define freeaddrinfo(a)            port_freeaddrinfo(a)
#define gai_strerror(e)            port_gai_strerror(e)
#define inet_addr(s)               port_inet_addr(s)
#define inet_ntoa(a)               port_inet_ntoa(a)
#define inet_pton(f, s, d)         port_inet_pton(f, s, d)
#define inet_ntop(f, s, d, n)      port_inet_ntop(f, s, d, n)
#endif
