#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/types.h>
#include <sys/uio.h>
#include <time.h>
#include <unistd.h>
#define CHECK(condition, message)                                           \
  do {                                                                      \
    if (!(condition)) {                                                     \
      int saved_errno = errno;                                              \
      fprintf(stderr, "FAIL: %s", message);                                 \
      if (saved_errno != 0) fprintf(stderr, ": %s", strerror(saved_errno)); \
      fputc('\n', stderr);                                                  \
      return 1;                                                             \
    }                                                                       \
  } while (0)

static int bind_loopback(struct sockaddr_in* addr) {
  int fd = socket(AF_INET, SOCK_DGRAM, 0);
  if (fd < 0) return -1;
  memset(addr, 0, sizeof(*addr));
  addr->sin_family = AF_INET;
  addr->sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  if (bind(fd, (struct sockaddr*)addr, sizeof(*addr)) < 0) {
    close(fd);
    return -1;
  }
  socklen_t len = sizeof(*addr);
  if (getsockname(fd, (struct sockaddr*)addr, &len) < 0) {
    close(fd);
    return -1;
  }
  return fd;
}

static int send_to(int fd, const struct sockaddr_in* dst, const char* data,
                   size_t len) {
  return sendto(fd, data, len, 0, (const struct sockaddr*)dst, sizeof(*dst)) ==
         (ssize_t)len;
}

struct pending_read {
  int fd;
  pthread_mutex_t mutex;
  pthread_cond_t condition;
  int started;
  pid_t tid;
  ssize_t result;
  int error;
  atomic_int returned;
  char data[8];
};

static void* read_before_bind(void* opaque) {
  struct pending_read* pending = opaque;
  pending->tid = (pid_t)syscall(SYS_gettid);
  pthread_mutex_lock(&pending->mutex);
  pending->started = 1;
  pthread_cond_signal(&pending->condition);
  pthread_mutex_unlock(&pending->mutex);

  errno = 0;
  pending->result = read(pending->fd, pending->data, sizeof(pending->data));
  pending->error = errno;
  return NULL;
}

static int task_is_sleeping(pid_t tid) {
  char path[96];
  char line[1024];
  snprintf(path, sizeof(path), "/proc/self/task/%ld/stat", (long)tid);
  FILE* status = fopen(path, "r");
  if (status == NULL) return 0;
  int found = fgets(line, sizeof(line), status) != NULL;
  fclose(status);
  if (!found) return 0;

  char* command_end = strrchr(line, ')');
  return command_end != NULL && command_end[1] == ' ' &&
         (command_end[2] == 'S' || command_end[2] == 'D');
}

static int wait_for_task_sleep(pid_t tid) {
  struct timespec interval = {.tv_sec = 0, .tv_nsec = 1000000};
  for (int attempt = 0; attempt < 2000; attempt++) {
    if (task_is_sleeping(tid)) return 1;
    nanosleep(&interval, NULL);
  }
  return 0;
}
static int wait_for_readable(int fd, int timeout_ms) {
  struct pollfd readable = {.fd = fd, .events = POLLIN};
  int result;
  do {
    result = poll(&readable, 1, timeout_ms);
  } while (result < 0 && errno == EINTR);
  return result == 1 && (readable.revents & POLLIN);
}

static int wait_for_atomic_set(atomic_int* flag, int timeout_ms) {
  struct timespec interval = {.tv_sec = 0, .tv_nsec = 1000000};
  for (int attempt = 0; attempt < timeout_ms; attempt++) {
    if (atomic_load_explicit(flag, memory_order_acquire)) return 1;
    nanosleep(&interval, NULL);
  }
  return atomic_load_explicit(flag, memory_order_acquire);
}

static int test_read_waits_across_bind(void) {
  int receiver = socket(AF_INET, SOCK_DGRAM, 0);
  if (receiver < 0) return 1;
  struct timeval timeout = {.tv_sec = 5, .tv_usec = 0};
  if (setsockopt(receiver, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) <
      0) {
    perror("setsockopt SO_RCVTIMEO");
    close(receiver);
    return 1;
  }

  struct pending_read pending = {.fd = receiver};
  if (pthread_mutex_init(&pending.mutex, NULL) != 0 ||
      pthread_cond_init(&pending.condition, NULL) != 0) {
    fputs("FAIL: initialize pending-read synchronization\n", stderr);
    close(receiver);
    return 1;
  }
  pthread_t thread;
  if (pthread_create(&thread, NULL, read_before_bind, &pending) != 0) {
    fputs("FAIL: create pending-read thread\n", stderr);
    close(receiver);
    return 1;
  }

  pthread_mutex_lock(&pending.mutex);
  while (!pending.started)
    pthread_cond_wait(&pending.condition, &pending.mutex);
  pthread_mutex_unlock(&pending.mutex);
  if (!wait_for_task_sleep(pending.tid)) {
    fputs("FAIL: reader thread never appeared sleeping in /proc task stat\n",
          stderr);
    pthread_join(thread, NULL);
    pthread_cond_destroy(&pending.condition);
    pthread_mutex_destroy(&pending.mutex);
    close(receiver);
    return 1;
  }
  puts("PASS blocking read is observed sleeping in /proc before bind");

  struct sockaddr_in receiver_addr = {0};
  receiver_addr.sin_family = AF_INET;
  receiver_addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  if (bind(receiver, (struct sockaddr*)&receiver_addr, sizeof(receiver_addr)) <
      0) {
    perror("bind after blocking read");
    return 1;
  }
  socklen_t addr_len = sizeof(receiver_addr);
  if (getsockname(receiver, (struct sockaddr*)&receiver_addr, &addr_len) < 0) {
    perror("getsockname after bind");
    return 1;
  }
  int sender = socket(AF_INET, SOCK_DGRAM, 0);
  if (sender < 0 || !send_to(sender, &receiver_addr, "wake", 4)) {
    perror("send after bind");
    return 1;
  }
  close(sender);

  if (pthread_join(thread, NULL) != 0) {
    fputs("FAIL: join pending-read thread\n", stderr);
    return 1;
  }
  int passed = pending.result == 4 && !memcmp(pending.data, "wake", 4);
  if (!passed) {
    fprintf(stderr, "FAIL: read did not wake after bind (n=%zd errno=%d)\n",
            pending.result, pending.error);
  } else {
    puts("PASS blocking read wakes when another thread binds then receives");
  }
  pthread_cond_destroy(&pending.condition);
  pthread_mutex_destroy(&pending.mutex);
  close(receiver);
  return passed ? 0 : 1;
}
static void* recv_before_unbound_shutdown(void* opaque) {
  struct pending_read* pending = opaque;
  pending->tid = (pid_t)syscall(SYS_gettid);
  pthread_mutex_lock(&pending->mutex);
  pending->started = 1;
  pthread_cond_signal(&pending->condition);
  pthread_mutex_unlock(&pending->mutex);

  errno = 0;
  pending->result = recv(pending->fd, pending->data, sizeof(pending->data), 0);
  pending->error = errno;
  atomic_store_explicit(&pending->returned, 1, memory_order_release);
  return NULL;
}

static int test_unbound_recv_shutdown(void) {
  int receiver = socket(AF_INET, SOCK_DGRAM, 0);
  if (receiver < 0) return 1;
  struct timeval timeout = {.tv_sec = 1, .tv_usec = 0};
  if (setsockopt(receiver, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) <
      0) {
    perror("setsockopt SO_RCVTIMEO before shutdown");
    close(receiver);
    return 1;
  }

  struct pending_read pending = {.fd = receiver, .result = -2, .error = -2};
  atomic_init(&pending.returned, 0);
  if (pthread_mutex_init(&pending.mutex, NULL) != 0 ||
      pthread_cond_init(&pending.condition, NULL) != 0) {
    fputs("FAIL: initialize shutdown-read synchronization\n", stderr);
    close(receiver);
    return 1;
  }
  pthread_t thread;
  if (pthread_create(&thread, NULL, recv_before_unbound_shutdown, &pending) !=
      0) {
    fputs("FAIL: create shutdown-read thread\n", stderr);
    pthread_cond_destroy(&pending.condition);
    pthread_mutex_destroy(&pending.mutex);
    close(receiver);
    return 1;
  }

  pthread_mutex_lock(&pending.mutex);
  while (!pending.started)
    pthread_cond_wait(&pending.condition, &pending.mutex);
  pthread_mutex_unlock(&pending.mutex);
  if (!wait_for_task_sleep(pending.tid)) {
    fputs("FAIL: unbound recv thread never slept in /proc task stat\n", stderr);
    pthread_join(thread, NULL);
    pthread_cond_destroy(&pending.condition);
    pthread_mutex_destroy(&pending.mutex);
    close(receiver);
    return 1;
  }
  puts("PASS unbound recv is observed sleeping before shutdown");

  errno = 0;
  int shutdown_result = shutdown(receiver, SHUT_RD);
  int shutdown_error = errno;
  if (shutdown_result != -1 || shutdown_error != ENOTCONN) {
    fprintf(
        stderr,
        "FAIL: unbound UDP shutdown expected ENOTCONN (result=%d errno=%d)\n",
        shutdown_result, shutdown_error);
  } else {
    puts("PASS unbound UDP shutdown returns ENOTCONN");
  }

  int reader_returned = wait_for_atomic_set(&pending.returned, 2000);
  int reader_still_sleeping = task_is_sleeping(pending.tid);
  int join_result = pthread_join(thread, NULL);
  int woke_with_eof = pending.result == 0 && pending.error == 0;
  if (join_result != 0 || !reader_returned || reader_still_sleeping ||
      !woke_with_eof) {
    fprintf(stderr,
            "FAIL: unbound shutdown should wake recv with EOF "
            "(join=%d returned=%d sleeping=%d result=%zd errno=%d)\n",
            join_result, reader_returned, reader_still_sleeping, pending.result,
            pending.error);
  } else {
    puts("PASS failed unbound shutdown wakes blocked recv with EOF");
  }

  if (shutdown_result != -1 || shutdown_error != ENOTCONN || join_result != 0 ||
      !reader_returned || reader_still_sleeping || !woke_with_eof)
    return 1;

  int failed = 0;
  struct sockaddr_in receiver_addr = {
      .sin_family = AF_INET,
      .sin_port = 0,
      .sin_addr = {.s_addr = htonl(INADDR_LOOPBACK)},
  };
  if (bind(receiver, (struct sockaddr*)&receiver_addr, sizeof(receiver_addr)) <
      0) {
    perror("bind after failed unbound shutdown");
    return 1;
  }
  socklen_t receiver_addr_len = sizeof(receiver_addr);
  if (getsockname(receiver, (struct sockaddr*)&receiver_addr,
                  &receiver_addr_len) < 0) {
    perror("getsockname after failed unbound shutdown");
    return 1;
  }

  struct pollfd writable = {.fd = receiver, .events = POLLOUT};
  int poll_write_result = poll(&writable, 1, 0);
  if (poll_write_result != 1 || !(writable.revents & POLLOUT)) {
    fprintf(stderr,
            "FAIL: failed unbound shutdown lost POLLOUT after bind "
            "(poll=%d revents=0x%x errno=%d)\n",
            poll_write_result, writable.revents, errno);
    failed = 1;
  } else {
    puts("PASS failed unbound shutdown allows POLLOUT after bind");
  }

  int sender = socket(AF_INET, SOCK_DGRAM, 0);
  if (sender < 0 || !send_to(sender, &receiver_addr, "after", 5)) {
    perror("send datagram after failed unbound shutdown and bind");
    if (sender >= 0) close(sender);
    return 1;
  }
  struct pollfd readable_writable = {
      .fd = receiver,
      .events = POLLIN | POLLOUT,
  };
  int poll_both_result = poll(&readable_writable, 1, 1000);
  if (poll_both_result != 1 || !(readable_writable.revents & POLLIN) ||
      !(readable_writable.revents & POLLOUT)) {
    fprintf(stderr,
            "FAIL: queued receive lost POLLIN/POLLOUT after failed "
            "unbound shutdown (poll=%d revents=0x%x errno=%d)\n",
            poll_both_result, readable_writable.revents, errno);
    failed = 1;
  }
  char rebound_data[8] = {0};
  ssize_t rebound_read = read(receiver, rebound_data, sizeof(rebound_data));
  if (rebound_read != 5 || memcmp(rebound_data, "after", 5)) {
    fprintf(stderr,
            "FAIL: queued datagram after failed unbound shutdown was not "
            "received (read=%zd errno=%d)\n",
            rebound_read, errno);
    failed = 1;
  } else {
    puts("PASS failed unbound shutdown preserves data queued after bind");
  }
  close(sender);

  pthread_cond_destroy(&pending.condition);
  pthread_mutex_destroy(&pending.mutex);
  close(receiver);
  return failed ? 1 : 0;
}

struct shutdown_bind_read {
  int fd;
  pthread_mutex_t mutex;
  pthread_cond_t condition;
  int started;
  pid_t tid;
  ssize_t result;
  int error;
  atomic_int returned;
  char data[8];
};

static void* read_during_shutdown_bind(void* opaque) {
  struct shutdown_bind_read* pending = opaque;
  pending->tid = (pid_t)syscall(SYS_gettid);
  pthread_mutex_lock(&pending->mutex);
  pending->started = 1;
  pthread_cond_signal(&pending->condition);
  pthread_mutex_unlock(&pending->mutex);

  errno = 0;
  pending->result = recv(pending->fd, pending->data, sizeof(pending->data), 0);
  pending->error = errno;
  atomic_store_explicit(&pending->returned, 1, memory_order_release);
  return NULL;
}

static int test_unbound_shutdown_bind_race_once(void) {
  int receiver = socket(AF_INET, SOCK_DGRAM, 0);
  if (receiver < 0) return 1;
  struct timeval timeout = {.tv_sec = 1, .tv_usec = 0};
  if (setsockopt(receiver, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) <
      0) {
    perror("setsockopt shutdown-bind race timeout");
    close(receiver);
    return 1;
  }

  struct shutdown_bind_read pending = {
      .fd = receiver, .result = -2, .error = -2};
  atomic_init(&pending.returned, 0);
  if (pthread_mutex_init(&pending.mutex, NULL) != 0) {
    fputs("FAIL: initialize shutdown-bind race mutex\n", stderr);
    close(receiver);
    return 1;
  }
  if (pthread_cond_init(&pending.condition, NULL) != 0) {
    fputs("FAIL: initialize shutdown-bind race condition\n", stderr);
    pthread_mutex_destroy(&pending.mutex);
    close(receiver);
    return 1;
  }

  pthread_t thread;
  int thread_created = 0;
  int thread_joined = 0;
  int sender = -1;
  if (pthread_create(&thread, NULL, read_during_shutdown_bind, &pending) != 0) {
    fputs("FAIL: create shutdown-bind reader\n", stderr);
    goto fail;
  }
  thread_created = 1;
  pthread_mutex_lock(&pending.mutex);
  while (!pending.started)
    pthread_cond_wait(&pending.condition, &pending.mutex);
  pthread_mutex_unlock(&pending.mutex);
  if (!wait_for_task_sleep(pending.tid)) {
    fputs("FAIL: shutdown-bind recv was not observed sleeping\n", stderr);
    goto fail;
  }

  errno = 0;
  int shutdown_result = shutdown(receiver, SHUT_RD);
  int shutdown_error = errno;
  if (shutdown_result != -1 || shutdown_error != ENOTCONN) {
    fprintf(stderr,
            "FAIL: unbound shutdown before bind expected ENOTCONN "
            "(result=%d errno=%d)\n",
            shutdown_result, shutdown_error);
    goto fail;
  }
  int returned_before_bind =
      atomic_load_explicit(&pending.returned, memory_order_acquire);

  struct sockaddr_in receiver_addr = {
      .sin_family = AF_INET,
      .sin_port = 0,
      .sin_addr = {.s_addr = htonl(INADDR_LOOPBACK)},
  };
  if (bind(receiver, (struct sockaddr*)&receiver_addr, sizeof(receiver_addr)) <
      0) {
    perror("bind after waking shutdown reader");
    goto fail;
  }
  socklen_t receiver_addr_len = sizeof(receiver_addr);
  if (getsockname(receiver, (struct sockaddr*)&receiver_addr,
                  &receiver_addr_len) < 0) {
    perror("getsockname after waking shutdown reader");
    goto fail;
  }
  sender = socket(AF_INET, SOCK_DGRAM, 0);
  if (sender < 0 || !send_to(sender, &receiver_addr, "after", 5)) {
    perror("queue datagram after binding shutdown reader");
    goto fail;
  }
  int returned_before_join =
      atomic_load_explicit(&pending.returned, memory_order_acquire);
  if (pthread_join(thread, NULL) != 0) {
    fputs("FAIL: join shutdown-bind reader\n", stderr);
    goto fail;
  }
  thread_joined = 1;
  printf("SHUTDOWN_BIND_DIAG returned_before_bind=%d returned_before_join=%d\n",
         returned_before_bind, returned_before_join);
  if (pending.result != 0 || pending.error != 0) {
    fprintf(stderr,
            "FAIL: blocked recv did not retain shutdown EOF across bind "
            "(received=%zd errno=%d)\n",
            pending.result, pending.error);
    goto fail;
  }
  struct pollfd queued_readable = {.fd = receiver, .events = POLLIN};
  int queued_ready = poll(&queued_readable, 1, 1000);
  if (queued_ready != 1 || !(queued_readable.revents & POLLIN)) {
    fprintf(stderr,
            "FAIL: datagram queued after shutdown/bind did not become readable "
            "(poll=%d revents=0x%x errno=%d)\n",
            queued_ready, queued_readable.revents, errno);
    goto fail;
  }
  char queued[8] = {0};
  errno = 0;
  ssize_t queued_result = recv(receiver, queued, sizeof(queued), MSG_DONTWAIT);
  if (queued_result != 5 || memcmp(queued, "after", 5)) {
    fprintf(stderr,
            "FAIL: shutdown reader consumed datagram queued after bind "
            "(received=%zd errno=%d)\n",
            queued_result, errno);
    goto fail;
  }
  close(sender);
  close(receiver);
  pthread_cond_destroy(&pending.condition);
  pthread_mutex_destroy(&pending.mutex);
  return 0;

fail:
  if (thread_created && !thread_joined) {
    shutdown(receiver, SHUT_RD);
    pthread_join(thread, NULL);
  }
  if (sender >= 0) close(sender);
  close(receiver);
  pthread_cond_destroy(&pending.condition);
  pthread_mutex_destroy(&pending.mutex);
  return 1;
}
static int test_unbound_shutdown_bind_race(void) {
  for (int iteration = 0; iteration < 32; iteration++) {
    if (test_unbound_shutdown_bind_race_once() != 0) {
      fprintf(stderr,
              "FAIL: shutdown/bind receive ordering on iteration %d/32\n",
              iteration + 1);
      return 1;
    }
  }
  puts(
      "PASS blocked recv retains shutdown EOF across bind and preserves later "
      "datagram");
  return 0;
}

static void init_address_sentinel(struct sockaddr_in* address) {
  memset(address, 0xa5, sizeof(*address));
  address->sin_family = (sa_family_t)0x5151;
  address->sin_port = htons(0x2345);
  address->sin_addr.s_addr = htonl(0x12345678);
}

static int test_shutdown_eof_address_outputs(void) {
  char data[8];
  int fd = socket(AF_INET, SOCK_DGRAM, 0);
  if (fd < 0) return 1;
  struct timeval timeout = {.tv_sec = 1, .tv_usec = 0};
  if (setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) < 0) {
    perror("setsockopt shutdown EOF recvfrom timeout");
    close(fd);
    return 1;
  }
  errno = 0;
  int shutdown_result = shutdown(fd, SHUT_RD);
  int shutdown_error = errno;
  struct sockaddr_in from;
  init_address_sentinel(&from);
  struct sockaddr_in before = from;
  socklen_t from_len = sizeof(from);
  errno = 0;
  ssize_t received =
      recvfrom(fd, data, sizeof(data), 0, (struct sockaddr*)&from, &from_len);
  if (shutdown_result != -1 || shutdown_error != ENOTCONN || received != 0 ||
      from_len != 0 || memcmp(&from, &before, sizeof(from)) != 0) {
    fprintf(stderr,
            "FAIL: shutdown EOF recvfrom address output "
            "(shutdown=%d/%d recv=%zd len=%u unchanged=%d)\n",
            shutdown_result, shutdown_error, received, from_len,
            memcmp(&from, &before, sizeof(from)) == 0);
    close(fd);
    return 1;
  }
  puts(
      "PASS shutdown EOF recvfrom preserves address sentinel and sets length "
      "zero");
  close(fd);

  fd = socket(AF_INET, SOCK_DGRAM, 0);
  if (fd < 0) return 1;
  if (setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) < 0) {
    perror("setsockopt shutdown EOF recvmsg timeout");
    close(fd);
    return 1;
  }
  errno = 0;
  shutdown_result = shutdown(fd, SHUT_RD);
  shutdown_error = errno;
  init_address_sentinel(&from);
  before = from;
  struct iovec iov = {.iov_base = data, .iov_len = sizeof(data)};
  struct msghdr message = {
      .msg_name = &from,
      .msg_namelen = sizeof(from),
      .msg_iov = &iov,
      .msg_iovlen = 1,
  };
  errno = 0;
  received = recvmsg(fd, &message, 0);
  if (shutdown_result != -1 || shutdown_error != ENOTCONN || received != 0 ||
      message.msg_namelen != 0 || memcmp(&from, &before, sizeof(from)) != 0) {
    fprintf(stderr,
            "FAIL: shutdown EOF recvmsg address output "
            "(shutdown=%d/%d recv=%zd namelen=%u unchanged=%d)\n",
            shutdown_result, shutdown_error, received, message.msg_namelen,
            memcmp(&from, &before, sizeof(from)) == 0);
    close(fd);
    return 1;
  }
  puts(
      "PASS shutdown EOF recvmsg preserves name sentinel and sets length zero");
  close(fd);
  return 0;
}

static int test_read_waits_across_reconnect(void) {
  struct sockaddr_in receiver_addr, old_peer_addr, new_peer_addr;
  int receiver = bind_loopback(&receiver_addr);
  int old_peer = bind_loopback(&old_peer_addr);
  int new_peer = bind_loopback(&new_peer_addr);
  if (receiver < 0 || old_peer < 0 || new_peer < 0) {
    fputs("FAIL: bind sockets for reconnect test\n", stderr);
    if (receiver >= 0) close(receiver);
    if (old_peer >= 0) close(old_peer);
    if (new_peer >= 0) close(new_peer);
    return 1;
  }

  struct timeval timeout = {.tv_sec = 5, .tv_usec = 0};
  if (setsockopt(receiver, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) <
          0 ||
      connect(receiver, (struct sockaddr*)&old_peer_addr,
              sizeof(old_peer_addr)) < 0) {
    perror("prepare connected read before reconnect");
    close(receiver);
    close(old_peer);
    close(new_peer);
    return 1;
  }

  struct pending_read pending = {.fd = receiver};
  if (pthread_mutex_init(&pending.mutex, NULL) != 0 ||
      pthread_cond_init(&pending.condition, NULL) != 0) {
    fputs("FAIL: initialize reconnect-read synchronization\n", stderr);
    close(receiver);
    close(old_peer);
    close(new_peer);
    return 1;
  }
  pthread_t thread;
  if (pthread_create(&thread, NULL, read_before_bind, &pending) != 0) {
    fputs("FAIL: create reconnect-read thread\n", stderr);
    close(receiver);
    close(old_peer);
    close(new_peer);
    return 1;
  }

  pthread_mutex_lock(&pending.mutex);
  while (!pending.started)
    pthread_cond_wait(&pending.condition, &pending.mutex);
  pthread_mutex_unlock(&pending.mutex);
  if (!wait_for_task_sleep(pending.tid)) {
    fputs("FAIL: connected reader never appeared sleeping in /proc task stat\n",
          stderr);
    pthread_join(thread, NULL);
    pthread_cond_destroy(&pending.condition);
    pthread_mutex_destroy(&pending.mutex);
    close(receiver);
    close(old_peer);
    close(new_peer);
    return 1;
  }
  puts("PASS connected read is observed sleeping before reconnect");

  if (connect(receiver, (struct sockaddr*)&new_peer_addr,
              sizeof(new_peer_addr)) < 0 ||
      !send_to(new_peer, &receiver_addr, "next", 4)) {
    perror("reconnect and send to new UDP peer");
    pthread_join(thread, NULL);
    pthread_cond_destroy(&pending.condition);
    pthread_mutex_destroy(&pending.mutex);
    close(receiver);
    close(old_peer);
    close(new_peer);
    return 1;
  }
  pthread_join(thread, NULL);
  int passed = pending.result == 4 && !memcmp(pending.data, "next", 4);
  if (!passed) {
    fprintf(stderr,
            "FAIL: connected read missed new peer after reconnect "
            "(n=%zd errno=%d)\n",
            pending.result, pending.error);
  } else {
    puts("PASS connected read wakes for the new peer after reconnect");
  }
  pthread_cond_destroy(&pending.condition);
  pthread_mutex_destroy(&pending.mutex);
  close(receiver);
  close(old_peer);
  close(new_peer);
  return passed ? 0 : 1;
}

static int test_reconnect_filters_new_datagrams_only(void) {
  struct sockaddr_in receiver_addr, old_peer_addr, new_peer_addr, from;
  char data[32] = {0};
  int receiver = bind_loopback(&receiver_addr);
  int old_peer = bind_loopback(&old_peer_addr);
  int new_peer = bind_loopback(&new_peer_addr);
  if (receiver < 0 || old_peer < 0 || new_peer < 0) {
    fputs("FAIL: bind sockets for queued-reconnect test\n", stderr);
    if (receiver >= 0) close(receiver);
    if (old_peer >= 0) close(old_peer);
    if (new_peer >= 0) close(new_peer);
    return 1;
  }

  struct timeval timeout = {.tv_sec = 5, .tv_usec = 0};
  if (setsockopt(receiver, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) <
          0 ||
      connect(receiver, (struct sockaddr*)&old_peer_addr,
              sizeof(old_peer_addr)) < 0 ||
      !send_to(old_peer, &receiver_addr, "old", 3)) {
    perror("prepare queued datagram before reconnect");
    goto fail;
  }

  struct pollfd event = {.fd = receiver, .events = POLLIN};
  if (poll(&event, 1, 1000) != 1 || !(event.revents & POLLIN)) {
    fputs("FAIL: old-peer datagram was not queued before reconnect\n", stderr);
    goto fail;
  }
  if (connect(receiver, (struct sockaddr*)&new_peer_addr,
              sizeof(new_peer_addr)) < 0) {
    perror("reconnect to new UDP peer");
    goto fail;
  }

  socklen_t from_len = sizeof(from);
  ssize_t received = recvfrom(receiver, data, sizeof(data), 0,
                              (struct sockaddr*)&from, &from_len);
  if (received != 3 || memcmp(data, "old", 3) ||
      from.sin_port != old_peer_addr.sin_port) {
    fprintf(stderr,
            "FAIL: reconnect did not preserve queued old-peer packet "
            "(n=%zd errno=%d)\n",
            received, errno);
    goto fail;
  }
  puts("PASS reconnect preserves datagram queued from former peer");

  if (!send_to(old_peer, &receiver_addr, "stale", 5) ||
      !send_to(new_peer, &receiver_addr, "new", 3)) {
    perror("send datagrams after UDP reconnect");
    goto fail;
  }
  from_len = sizeof(from);
  received = recvfrom(receiver, data, sizeof(data), 0, (struct sockaddr*)&from,
                      &from_len);
  if (received != 3 || memcmp(data, "new", 3) ||
      from.sin_port != new_peer_addr.sin_port) {
    fprintf(stderr,
            "FAIL: post-reconnect receive did not filter former peer "
            "(n=%zd errno=%d)\n",
            received, errno);
    goto fail;
  }
  puts("PASS reconnect filters subsequent datagrams from former peer");
  close(receiver);
  close(old_peer);
  close(new_peer);
  return 0;

fail:
  close(receiver);
  close(old_peer);
  close(new_peer);
  return 1;
}

int main(void) {
  char buf[32] = {0};
  int unbound = socket(AF_INET, SOCK_DGRAM | SOCK_NONBLOCK, 0);
  CHECK(unbound >= 0, "create unbound nonblocking socket");
  errno = 0;
  CHECK(read(unbound, buf, sizeof(buf)) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "unbound nonblocking read");
  puts("PASS unbound nonblocking read returns EAGAIN");
  errno = 0;
  CHECK(recv(unbound, buf, sizeof(buf), 0) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "unbound nonblocking recv");
  puts("PASS unbound nonblocking recv returns EAGAIN");
  errno = 0;
  CHECK(recvfrom(unbound, buf, sizeof(buf), 0, NULL, NULL) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "unbound nonblocking recvfrom");
  puts("PASS unbound nonblocking recvfrom returns EAGAIN");
  close(unbound);

  CHECK(test_read_waits_across_bind() == 0, "blocking read wakeup");
  CHECK(test_unbound_recv_shutdown() == 0, "unbound recv shutdown behavior");
  CHECK(test_unbound_shutdown_bind_race() == 0,
        "shutdown wake persists across bind before blocked recv resumes");
  CHECK(test_shutdown_eof_address_outputs() == 0,
        "shutdown EOF receive address outputs");
  CHECK(test_read_waits_across_reconnect() == 0,
        "connected read across reconnect");
  CHECK(test_reconnect_filters_new_datagrams_only() == 0,
        "UDP reconnect queue filtering");

  struct sockaddr_in receiver_addr, sender_addr, from;
  int receiver = bind_loopback(&receiver_addr);
  int sender = bind_loopback(&sender_addr);
  CHECK(receiver >= 0 && sender >= 0, "bind_loopback");

  CHECK(send_to(sender, &receiver_addr, "read", 4), "sendto read");
  CHECK(read(receiver, buf, sizeof(buf)) == 4 && !memcmp(buf, "read", 4),
        "unconnected read");
  puts("PASS unconnected read");

  CHECK(send_to(sender, &receiver_addr, "recv", 4), "sendto recv");
  CHECK(recv(receiver, buf, sizeof(buf), 0) == 4 && !memcmp(buf, "recv", 4),
        "unconnected recv");
  puts("PASS unconnected recv");

  CHECK(send_to(sender, &receiver_addr, "from", 4), "sendto recvfrom");
  socklen_t from_len = sizeof(from);
  CHECK(recvfrom(receiver, buf, sizeof(buf), 0, (struct sockaddr*)&from,
                 &from_len) == 4 &&
            !memcmp(buf, "from", 4) && from.sin_port == sender_addr.sin_port,
        "unconnected recvfrom");
  puts("PASS unconnected recvfrom returns source");

  CHECK(send_to(sender, &receiver_addr, "", 0), "send zero datagram recvfrom");
  init_address_sentinel(&from);
  from_len = sizeof(from);
  CHECK(recvfrom(receiver, buf, sizeof(buf), 0, (struct sockaddr*)&from,
                 &from_len) == 0 &&
            from_len == sizeof(from) && from.sin_family == AF_INET &&
            from.sin_addr.s_addr == sender_addr.sin_addr.s_addr &&
            from.sin_port == sender_addr.sin_port,
        "zero-length datagram recvfrom source");
  puts("PASS zero-length recvfrom returns zero with source address");

  CHECK(send_to(sender, &receiver_addr, "", 0), "send zero datagram recvmsg");
  init_address_sentinel(&from);
  struct iovec zero_iov = {.iov_base = buf, .iov_len = sizeof(buf)};
  struct msghdr zero_message = {
      .msg_name = &from,
      .msg_namelen = sizeof(from),
      .msg_iov = &zero_iov,
      .msg_iovlen = 1,
  };
  CHECK(recvmsg(receiver, &zero_message, 0) == 0 &&
            zero_message.msg_namelen == sizeof(from) &&
            from.sin_family == AF_INET &&
            from.sin_addr.s_addr == sender_addr.sin_addr.s_addr &&
            from.sin_port == sender_addr.sin_port,
        "zero-length datagram recvmsg source");
  puts("PASS zero-length recvmsg returns source address");

  const char payload[] = "truncate";
  CHECK(send_to(sender, &receiver_addr, payload, sizeof(payload) - 1),
        "send truncation datagram");
  from_len = sizeof(from);
  CHECK(
      recvfrom(receiver, buf, 3, 0, (struct sockaddr*)&from, &from_len) == 3 &&
          !memcmp(buf, "tru", 3),
      "short buffer truncation");
  puts("PASS short recv buffer returns copied length");

  CHECK(send_to(sender, &receiver_addr, payload, sizeof(payload) - 1),
        "send MSG_TRUNC datagram");
  from_len = sizeof(from);
  CHECK(recvfrom(receiver, buf, 3, MSG_TRUNC, (struct sockaddr*)&from,
                 &from_len) == (ssize_t)(sizeof(payload) - 1) &&
            !memcmp(buf, "tru", 3),
        "MSG_TRUNC full datagram length");
  puts("PASS MSG_TRUNC returns original datagram length");

  CHECK(fcntl(receiver, F_SETFL, O_NONBLOCK) == 0, "set O_NONBLOCK");
  CHECK(send_to(sender, &receiver_addr, payload, sizeof(payload) - 1),
        "send zero-capacity datagram");
  CHECK(wait_for_readable(receiver, 1000),
        "wait for zero-capacity datagram readiness");
  init_address_sentinel(&from);
  from_len = sizeof(from);
  CHECK(
      recvfrom(receiver, buf, 0, 0, (struct sockaddr*)&from, &from_len) == 0 &&
          from_len == sizeof(from) && from.sin_family == AF_INET &&
          from.sin_addr.s_addr == sender_addr.sin_addr.s_addr &&
          from.sin_port == sender_addr.sin_port,
      "zero-capacity receive reports source address");
  errno = 0;
  CHECK(recv(receiver, buf, sizeof(buf), 0) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "zero-capacity receive consumes datagram");
  puts("PASS zero-capacity recvfrom returns zero and consumes datagram");

  CHECK(send_to(sender, &receiver_addr, payload, sizeof(payload) - 1),
        "send zero-capacity MSG_TRUNC datagram");
  CHECK(wait_for_readable(receiver, 1000),
        "wait for zero-capacity MSG_TRUNC readiness");
  init_address_sentinel(&from);
  from_len = sizeof(from);
  CHECK(recvfrom(receiver, buf, 0, MSG_TRUNC, (struct sockaddr*)&from,
                 &from_len) == (ssize_t)(sizeof(payload) - 1) &&
            from_len == sizeof(from) && from.sin_family == AF_INET &&
            from.sin_addr.s_addr == sender_addr.sin_addr.s_addr &&
            from.sin_port == sender_addr.sin_port,
        "zero-capacity MSG_TRUNC source and original length");
  errno = 0;
  CHECK(recv(receiver, buf, sizeof(buf), 0) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "zero-capacity MSG_TRUNC consumes datagram");
  puts("PASS zero-capacity MSG_TRUNC returns original length");

  CHECK(send_to(sender, &receiver_addr, payload, sizeof(payload) - 1),
        "send zero-capacity recvmsg datagram");
  CHECK(wait_for_readable(receiver, 1000),
        "wait for zero-capacity recvmsg readiness");
  init_address_sentinel(&from);
  struct iovec zero_capacity_iov = {.iov_base = buf, .iov_len = 0};
  struct msghdr zero_capacity_message = {
      .msg_name = &from,
      .msg_namelen = sizeof(from),
      .msg_iov = &zero_capacity_iov,
      .msg_iovlen = 1,
  };
  CHECK(recvmsg(receiver, &zero_capacity_message, 0) == 0 &&
            zero_capacity_message.msg_namelen == sizeof(from) &&
            from.sin_family == AF_INET &&
            from.sin_addr.s_addr == sender_addr.sin_addr.s_addr &&
            from.sin_port == sender_addr.sin_port,
        "zero-capacity recvmsg reports source address");
  errno = 0;
  CHECK(recv(receiver, buf, sizeof(buf), 0) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "zero-capacity recvmsg consumes datagram");
  puts("PASS zero-capacity recvmsg returns zero and reports source address");

  errno = 0;
  CHECK(recv(receiver, buf, sizeof(buf), 0) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "nonblocking empty receive");
  puts("PASS nonblocking empty receive returns EAGAIN/EWOULDBLOCK");
  close(receiver);
  close(sender);

  struct sockaddr_in connected_addr, peer_addr, other_addr;
  int connected = bind_loopback(&connected_addr);
  int peer = bind_loopback(&peer_addr);
  int other = bind_loopback(&other_addr);
  CHECK(connected >= 0 && peer >= 0 && other >= 0, "bind connected sockets");
  CHECK(
      connect(connected, (struct sockaddr*)&peer_addr, sizeof(peer_addr)) == 0,
      "connect UDP receiver");
  CHECK(fcntl(connected, F_SETFL, O_NONBLOCK) == 0, "set connected O_NONBLOCK");

  for (int packet = 0; packet < 300; packet++)
    CHECK(send_to(other, &connected_addr, "wrong", 5),
          "send foreign packet while filling connected receive queue");
  CHECK(send_to(peer, &connected_addr, "right", 5),
        "send peer packet after foreign queue fill");
  CHECK(wait_for_readable(connected, 1000),
        "wait for connected peer after foreign queue fill");
  from_len = sizeof(from);
  CHECK(recvfrom(connected, buf, sizeof(buf), 0, (struct sockaddr*)&from,
                 &from_len) == 5 &&
            !memcmp(buf, "right", 5) && from.sin_port == peer_addr.sin_port,
        "foreign packets must not fill the connected receive queue");
  puts("PASS connected peer packet survives 300 foreign datagrams");

  struct pollfd poll_event = {.fd = connected, .events = POLLIN};
  CHECK(send_to(other, &connected_addr, "wrong", 5),
        "inject poll-only wrong peer packet");
  errno = 0;
  CHECK(poll(&poll_event, 1, 1000) == 0,
        "connected poll ignores its wrong peer packet");
  puts("PASS connected poll ignores independent wrong-peer packet");

  CHECK(send_to(other, &connected_addr, "wrong", 5),
        "inject recv-only wrong peer packet");
  struct pollfd recv_wrong_peer = {.fd = connected, .events = POLLIN};
  errno = 0;
  CHECK(poll(&recv_wrong_peer, 1, 1000) == 0,
        "connected recv remains unreadable for its wrong peer packet");
  errno = 0;
  CHECK(recv(connected, buf, sizeof(buf), 0) == -1 &&
            (errno == EAGAIN || errno == EWOULDBLOCK),
        "connected recv ignores its wrong peer packet");
  puts("PASS connected recv ignores independent wrong-peer packet");
  CHECK(send_to(peer, &connected_addr, "poll", 4),
        "send matching packet for poll");
  poll_event.revents = 0;
  errno = 0;
  CHECK(poll(&poll_event, 1, 1000) == 1 && (poll_event.revents & POLLIN),
        "connected poll reports matching peer");
  puts("PASS connected poll reports matching peer");
  from_len = sizeof(from);
  CHECK(recvfrom(connected, buf, sizeof(buf), 0, (struct sockaddr*)&from,
                 &from_len) == 4 &&
            !memcmp(buf, "poll", 4) && from.sin_port == peer_addr.sin_port,
        "connected recvfrom returns matching peer");
  puts("PASS connected recvfrom returns connected peer source");

  CHECK(send_to(other, &connected_addr, "wrong", 5),
        "send wrong peer before connected read");
  CHECK(send_to(peer, &connected_addr, "read", 4),
        "send matching peer before connected read");
  poll_event.revents = 0;
  errno = 0;
  CHECK(poll(&poll_event, 1, 1000) == 1 && (poll_event.revents & POLLIN),
        "poll connected read packet");
  CHECK(read(connected, buf, sizeof(buf)) == 4 && !memcmp(buf, "read", 4),
        "connected read peer filtering");
  puts("PASS connected read receives matching peer");

  CHECK(send_to(other, &connected_addr, "wrong", 5),
        "send wrong peer before connected recv");
  CHECK(send_to(peer, &connected_addr, "recv", 4),
        "send matching peer before connected recv");
  poll_event.revents = 0;
  errno = 0;
  CHECK(poll(&poll_event, 1, 1000) == 1 && (poll_event.revents & POLLIN),
        "poll connected recv packet");
  CHECK(recv(connected, buf, sizeof(buf), 0) == 4 && !memcmp(buf, "recv", 4),
        "connected recv peer filtering");
  puts("PASS connected recv receives matching peer");

  int epoll_fd = epoll_create1(0);
  CHECK(epoll_fd >= 0, "create connected UDP epoll set");
  struct epoll_event registration = {.events = EPOLLIN, .data.fd = connected};
  CHECK(epoll_ctl(epoll_fd, EPOLL_CTL_ADD, connected, &registration) == 0,
        "register connected UDP socket with epoll");
  struct epoll_event epoll_result = {0};
  CHECK(send_to(other, &connected_addr, "wrong", 5),
        "inject epoll-only wrong peer packet");
  CHECK(epoll_wait(epoll_fd, &epoll_result, 1, 1000) == 0,
        "connected epoll ignores wrong peer packet");
  CHECK(send_to(peer, &connected_addr, "right", 5),
        "send matching peer packet for epoll");
  int epoll_count = epoll_wait(epoll_fd, &epoll_result, 1, 1000);
  from_len = sizeof(from);
  ssize_t epoll_received = epoll_count == 1
                               ? recvfrom(connected, buf, sizeof(buf), 0,
                                          (struct sockaddr*)&from, &from_len)
                               : -1;
  int epoll_data_matches =
      epoll_count == 1 && epoll_result.data.fd == connected;
  if (epoll_count != 1 || !(epoll_result.events & EPOLLIN) ||
      !epoll_data_matches || epoll_received != 5 || memcmp(buf, "right", 5) ||
      from.sin_port != peer_addr.sin_port) {
    fprintf(stderr,
            "EPOLL_DIAG count=%d events=0x%x data=%d expected_data=%d "
            "recv=%zd errno=%d source_port=%u expected_port=%u\n",
            epoll_count, epoll_count == 1 ? epoll_result.events : 0,
            epoll_count == 1 ? epoll_result.data.fd : -1, connected,
            epoll_received, errno,
            epoll_received >= 0 ? ntohs(from.sin_port) : 0,
            ntohs(peer_addr.sin_port));
  }
  CHECK(epoll_count == 1 && (epoll_result.events & EPOLLIN) &&
            epoll_result.data.fd == connected && epoll_received == 5 &&
            !memcmp(buf, "right", 5) && from.sin_port == peer_addr.sin_port,
        "connected epoll ignores wrong peer and reports matching peer");
  puts("PASS epoll ignores wrong peer and returns matching data.fd");
  close(epoll_fd);

  CHECK(send_to(other, &connected_addr, "wrong", 5), "send wrong PEEK peer");
  CHECK(send_to(peer, &connected_addr, "right", 5), "send right PEEK peer");
  CHECK(wait_for_readable(connected, 1000),
        "wait for matching packet before MSG_PEEK");
  from_len = sizeof(from);
  CHECK(recvfrom(connected, buf, sizeof(buf), MSG_PEEK, (struct sockaddr*)&from,
                 &from_len) == 5 &&
            !memcmp(buf, "right", 5) && from.sin_port == peer_addr.sin_port,
        "MSG_PEEK filters mismatched connected peer");
  puts("PASS MSG_PEEK returns matching packet after wrong-source send");
  from_len = sizeof(from);
  CHECK(recvfrom(connected, buf, sizeof(buf), 0, (struct sockaddr*)&from,
                 &from_len) == 5 &&
            !memcmp(buf, "right", 5) && from.sin_port == peer_addr.sin_port,
        "receive after MSG_PEEK");
  puts("PASS receive after MSG_PEEK consumes matching packet");
  close(connected);
  close(peer);
  close(other);
  close(receiver);
  close(sender);
  return 0;
}
