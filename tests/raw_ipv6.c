#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <poll.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#define CHECK(expr)                                                     \
  do {                                                                  \
    if (!(expr)) {                                                      \
      fprintf(stderr, "FAIL line %d: %s (errno %d)\n", __LINE__, #expr, \
              errno);                                                   \
      return 1;                                                         \
    }                                                                   \
  } while (0)

int main(void) {
  const int proto = 253;
  struct sockaddr_in6 lo = {.sin6_family = AF_INET6,
                            .sin6_addr = IN6ADDR_LOOPBACK_INIT};
  int tx = socket(AF_INET6, SOCK_RAW, proto);
  int rx = socket(AF_INET6, SOCK_RAW | SOCK_NONBLOCK, proto);
  CHECK(tx >= 0 && rx >= 0);
  int off = 2;
  CHECK(!setsockopt(rx, IPPROTO_IPV6, IPV6_CHECKSUM, &off, sizeof(off)));
  unsigned char buf[] = {0xab, 0xcd, 0, 0, 0x55};
  CHECK(sendto(tx, buf, 5, 0, (void*)&lo, sizeof(lo)) == 5);
  struct pollfd p = {.fd = rx, .events = POLLIN};
  CHECK(poll(&p, 1, 10) == 0);
  CHECK(!setsockopt(tx, IPPROTO_IPV6, IPV6_CHECKSUM, &off, sizeof(off)));
  CHECK(sendto(tx, buf, 5, 0, (void*)&lo, sizeof(lo)) == 5);
  CHECK(poll(&p, 1, 1000) == 1);
  unsigned char received[5];
  CHECK(recv(rx, received, 5, MSG_PEEK) == 5);
  unsigned sum = 2 + proto + 5 + 0xabcd + 0x5500;
  unsigned expected = (~((sum & 65535) + (sum >> 16))) & 65535;
  CHECK(received[2] * 256u + received[3] == expected);
  CHECK(recv(rx, received, 1, MSG_TRUNC) == 5 && received[0] == 0xab);
  puts("PASS IPv6 checksum, invalid packet filtering, peek and truncation");
  int on = 1;
  CHECK(!setsockopt(rx, IPPROTO_IPV6, IPV6_RECVHOPLIMIT, &on, sizeof(on)));
  CHECK(!setsockopt(rx, IPPROTO_IPV6, IPV6_RECVTCLASS, &on, sizeof(on)));
  struct iovec iov = {buf, sizeof(buf)};
  union {
    struct cmsghdr align;
    unsigned char bytes[2 * CMSG_SPACE(sizeof(int))];
  } control = {0};
  struct msghdr msg = {.msg_name = &lo,
                       .msg_namelen = sizeof(lo),
                       .msg_iov = &iov,
                       .msg_iovlen = 1,
                       .msg_control = control.bytes,
                       .msg_controllen = sizeof(control)};
  struct cmsghdr* h = CMSG_FIRSTHDR(&msg);
  for (int i = 0; i < 2; i++) {
    CHECK(h);
    h->cmsg_len = CMSG_LEN(sizeof(int));
    h->cmsg_level = IPPROTO_IPV6;
    h->cmsg_type = i ? IPV6_HOPLIMIT : IPV6_TCLASS;
    int v = i ? 31 : 88;
    memcpy(CMSG_DATA(h), &v, sizeof(v));
    h = CMSG_NXTHDR(&msg, h);
  }
  h = CMSG_FIRSTHDR(&msg);
  h->cmsg_len = sizeof(control) + 1;
  CHECK(sendmsg(tx, &msg, 0) == -1 && errno == EINVAL);
  h->cmsg_len = CMSG_LEN(sizeof(int));
  CHECK(sendmsg(tx, &msg, 0) == 5);
  memset(control.bytes, 0, sizeof(control));
  CHECK(recvmsg(rx, &msg, 0) == 5);
  int seen = 0;
  for (h = CMSG_FIRSTHDR(&msg); h; h = CMSG_NXTHDR(&msg, h)) {
    int v;
    CHECK(h->cmsg_level == IPPROTO_IPV6 && h->cmsg_len == CMSG_LEN(sizeof(v)));
    memcpy(&v, CMSG_DATA(h), sizeof(v));
    if (h->cmsg_type == IPV6_HOPLIMIT && v == 31) seen |= 1;
    if (h->cmsg_type == IPV6_TCLASS && v == 88) seen |= 2;
  }
  CHECK(seen == 3);
  CHECK(sendto(tx, buf, 5, 0, (void*)&lo, sizeof(lo)) == 5);
  msg.msg_controllen = CMSG_SPACE(sizeof(int));
  CHECK(recvmsg(rx, &msg, 0) == 5 && (msg.msg_flags & MSG_CTRUNC));
  CHECK(sendto(tx, buf, 5, 0, (void*)&lo, sizeof(lo)) == 5);
  msg.msg_control = NULL;
  msg.msg_controllen = 0;
  CHECK(recvmsg(rx, &msg, 0) == 5 && (msg.msg_flags & MSG_CTRUNC));
  puts("PASS IPv6 control values, alignment and MSG_CTRUNC");
  CHECK(!close(rx) && !close(tx));
  CHECK(!setuid(65534));
  CHECK(socket(AF_INET6, SOCK_RAW, proto) == -1 && errno == EPERM);
  puts("PASS unprivileged raw socket denied");
  return 0;
}
