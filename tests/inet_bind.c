#include <arpa/inet.h>
#include <errno.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static int check_bind(int type, int family, unsigned ip, socklen_t len,
                      int expected) {
  union {
    struct sockaddr_in addr;
    struct sockaddr_storage storage;
  } input = {0};
  input.addr.sin_family = family;
  input.addr.sin_addr.s_addr = htonl(ip);
  int fd = socket(AF_INET, type, 0);
  if (fd < 0) {
    perror("socket");
    return 1;
  }
  int error = bind(fd, (struct sockaddr*)&input, len) < 0 ? errno : 0;
  struct sockaddr_in bound = {0};
  socklen_t size = sizeof(bound);
  int failed = error != expected;
  if (!error && (getsockname(fd, (struct sockaddr*)&bound, &size) < 0 ||
                 size != sizeof(bound) || bound.sin_family != AF_INET ||
                 bound.sin_addr.s_addr != htonl(ip) || !bound.sin_port))
    failed = 1;
  close(fd);
  printf("%s type=%d family=%d ip=%u len=%u errno=%d expected=%d port=%u\n",
         failed ? "FAIL" : "PASS", type, family, ip, len, error, expected,
         ntohs(bound.sin_port));
  return failed;
}

int main(void) {
  const int types[] = {SOCK_STREAM, SOCK_DGRAM};
  const socklen_t len = sizeof(struct sockaddr_in);
  int failures = 0;
  for (unsigned i = 0; i < sizeof(types) / sizeof(types[0]); i++) {
    int type = types[i];
    failures += check_bind(type, AF_UNSPEC, INADDR_ANY, len, 0);
    failures += check_bind(type, AF_UNSPEC, INADDR_LOOPBACK, len, EAFNOSUPPORT);
    failures += check_bind(type, AF_UNSPEC, INADDR_ANY, len - 1, EINVAL);
    failures += check_bind(type, AF_UNSPEC, INADDR_ANY, len + 1, 0);
    failures += check_bind(type, AF_INET, INADDR_ANY, len, 0);
    failures += check_bind(type, AF_INET, INADDR_ANY,
                           sizeof(struct sockaddr_storage), 0);
    failures += check_bind(type, AF_UNSPEC, INADDR_ANY,
                           sizeof(struct sockaddr_storage) + 1, EINVAL);
  }
  return failures != 0;
}
