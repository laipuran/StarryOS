#define _GNU_SOURCE

#include <dirent.h>
#include <errno.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include <sys/un.h>
#include <sys/wait.h>
#include <unistd.h>
#ifndef SYS_pidfd_open
#define SYS_pidfd_open 434
#endif
#ifndef SYS_pidfd_getfd
#define SYS_pidfd_getfd 438
#endif

struct bind_result {
  int result;
  int error;
};

static unsigned int address_sequence;

static int report_failure(const char* message, int error) {
  if (error != 0) {
    fprintf(stderr, "FAIL: %s: errno=%d (%s)\n", message, error,
            strerror(error));
  } else {
    fprintf(stderr, "FAIL: %s\n", message);
  }
  return -1;
}

static int make_address(struct sockaddr_un* address, socklen_t* length) {
  int name_length;

  memset(address, 0, sizeof(*address));
  address->sun_family = AF_UNIX;
  name_length = snprintf(address->sun_path + 1, sizeof(address->sun_path) - 1,
                         "starryos-t20261209-009-%u", address_sequence++);
  if (name_length < 0 || (size_t)name_length >= sizeof(address->sun_path) - 1) {
    return report_failure("abstract socket name does not fit", 0);
  }
  *length =
      (socklen_t)(offsetof(struct sockaddr_un, sun_path) + 1 + name_length);
  return 0;
}

static int new_socket(int type) {
  int fd = socket(AF_UNIX, type, 0);

  if (fd < 0) {
    report_failure("socket(AF_UNIX) failed", errno);
  }
  return fd;
}

static int bind_socket(int fd, const struct sockaddr_un* address,
                       socklen_t length) {
  if (bind(fd, (const struct sockaddr*)address, length) < 0) {
    return report_failure("bind(abstract address) failed", errno);
  }
  return 0;
}

static int bind_open(int type, const struct sockaddr_un* address,
                     socklen_t length) {
  int fd = new_socket(type);

  if (fd < 0) {
    return -1;
  }
  if (bind_socket(fd, address, length) < 0) {
    close(fd);
    return -1;
  }
  return fd;
}

static int expect_bind(int type, const struct sockaddr_un* address,
                       socklen_t length, int expected_error,
                       const char* description) {
  int fd = new_socket(type);
  int result;
  int error;

  if (fd < 0) {
    return -1;
  }
  errno = 0;
  result = bind(fd, (const struct sockaddr*)address, length);
  error = errno;
  close(fd);
  if (expected_error == 0 && result == 0) {
    return 0;
  }
  if (expected_error != 0 && result < 0 && error == expected_error) {
    return 0;
  }
  if (result == 0) {
    return report_failure(description, 0);
  }
  return report_failure(description, error);
}

static int write_all(int fd, const void* buffer, size_t length) {
  const char* cursor = buffer;

  while (length > 0) {
    ssize_t written = write(fd, cursor, length);
    if (written < 0 && errno == EINTR) {
      continue;
    }
    if (written <= 0) {
      return -1;
    }
    cursor += written;
    length -= (size_t)written;
  }
  return 0;
}

static int read_all(int fd, void* buffer, size_t length) {
  char* cursor = buffer;

  while (length > 0) {
    ssize_t received = read(fd, cursor, length);
    if (received < 0 && errno == EINTR) {
      continue;
    }
    if (received <= 0) {
      return -1;
    }
    cursor += received;
    length -= (size_t)received;
  }
  return 0;
}

static int close_checked(int fd, const char* description) {
  if (close(fd) < 0) {
    return report_failure(description, errno);
  }
  return 0;
}

static int test_same_process_last_reference(int type, const char* kind) {
  struct sockaddr_un address;
  socklen_t length;
  int fd;
  int duplicate;

  if (make_address(&address, &length) < 0) {
    return -1;
  }
  fd = bind_open(type, &address, length);
  if (fd < 0) {
    return -1;
  }
  duplicate = dup(fd);
  if (duplicate < 0) {
    close(fd);
    return report_failure("dup bound socket failed", errno);
  }
  if (close_checked(fd, "close original socket failed") < 0 ||
      expect_bind(
          type, &address, length, EADDRINUSE,
          "address must remain busy while dup holds the final reference") < 0 ||
      close_checked(duplicate, "close final dup reference failed") < 0 ||
      expect_bind(type, &address, length, 0,
                  "address must be reusable after the final same-process "
                  "reference closes") < 0) {
    return -1;
  }
  printf("PASS same-process final-reference close (%s)\n", kind);
  return 0;
}

static int wait_child(pid_t child) {
  int status;
  pid_t result;

  do {
    result = waitpid(child, &status, 0);
  } while (result < 0 && errno == EINTR);
  if (result != child || !WIFEXITED(status) || WEXITSTATUS(status) != 0) {
    return report_failure("waitpid for socket reference child failed", errno);
  }
  return 0;
}

static int test_cross_process_last_reference(int type, const char* kind) {
  struct sockaddr_un address;
  socklen_t length;
  int ready[2], release[2];
  int fd;
  int status = 0;
  char byte;
  pid_t child;

  if (make_address(&address, &length) < 0) {
    return -1;
  }
  fd = bind_open(type, &address, length);
  if (fd < 0) {
    return -1;
  }
  if (pipe(ready) < 0 || pipe(release) < 0) {
    close(fd);
    return report_failure("pipe for cross-process reference test failed",
                          errno);
  }
  child = fork();
  if (child < 0) {
    close(fd);
    return report_failure("fork for cross-process reference test failed",
                          errno);
  }
  if (child == 0) {
    close(ready[0]);
    close(release[1]);
    if (write_all(ready[1], "R", 1) < 0 || read_all(release[0], &byte, 1) < 0) {
      _exit(1);
    }
    _exit(0);
  }

  close(ready[1]);
  if (read_all(ready[0], &byte, 1) < 0) {
    status = report_failure("child did not retain its socket reference", errno);
  }
  if (close_checked(fd, "close parent socket reference failed") < 0) {
    status = -1;
  }
  if (expect_bind(
          type, &address, length, EADDRINUSE,
          "address must remain busy while child holds the final reference") <
      0) {
    status = -1;
  }
  if (write_all(release[1], "R", 1) < 0) {
    status = report_failure(
        "release child to exit with its socket reference failed", errno);
  }
  if (wait_child(child) < 0) {
    status = -1;
  }
  close(ready[0]);
  close(release[0]);
  close(release[1]);
  if (status < 0 ||
      expect_bind(
          type, &address, length, 0,
          "address must be reusable after the child exits with its final "
          "reference") < 0) {
    return -1;
  }
  printf("PASS cross-process final-reference process exit (%s)\n", kind);
  return 0;
}

static void concurrent_bind_child(int start_read, int result_write,
                                  int release_read, int type,
                                  const struct sockaddr_un* address,
                                  socklen_t length) {
  struct bind_result result = {.result = -1, .error = 0};
  char byte;
  int fd;

  if (read_all(start_read, &byte, 1) < 0) {
    _exit(1);
  }
  close(start_read);
  fd = socket(AF_UNIX, type, 0);
  if (fd < 0) {
    result.error = errno;
  } else if (bind(fd, (const struct sockaddr*)address, length) == 0) {
    result.result = 0;
  } else {
    result.error = errno;
  }
  if (write_all(result_write, &result, sizeof(result)) < 0 ||
      close(result_write) < 0) {
    _exit(1);
  }
  if (result.result == 0 && read_all(release_read, &byte, 1) < 0) {
    _exit(1);
  }
  close(release_read);
  if (fd >= 0 && close(fd) < 0) {
    _exit(1);
  }
  _exit(result.error == 0 || result.error == EADDRINUSE ? 0 : 1);
}

static int test_concurrent_bind(int type, const char* kind) {
  struct sockaddr_un address;
  struct bind_result results[2];
  socklen_t length;
  int start[2], result_pipe[2], release[2];
  pid_t children[2] = {-1, -1};
  int success_count = 0;
  int in_use_count = 0;
  char start_bytes[2] = {'G', 'G'};
  char release_bytes[2] = {'R', 'R'};
  int status = 0;

  if (make_address(&address, &length) < 0) {
    return -1;
  }
  if (pipe(start) < 0 || pipe(result_pipe) < 0 || pipe(release) < 0) {
    return report_failure("pipe for concurrent bind test failed", errno);
  }
  for (size_t i = 0; i < 2; i++) {
    children[i] = fork();
    if (children[i] < 0) {
      status = report_failure("fork for concurrent bind test failed", errno);
      break;
    }
    if (children[i] == 0) {
      close(start[1]);
      close(result_pipe[0]);
      close(release[1]);
      concurrent_bind_child(start[0], result_pipe[1], release[0], type,
                            &address, length);
    }
  }
  if (children[0] < 0 || children[1] < 0) {
    close(start[1]);
    close(start[0]);
    close(result_pipe[0]);
    close(result_pipe[1]);
    close(release[0]);
    close(release[1]);
    for (size_t i = 0; i < 2; i++) {
      if (children[i] > 0) {
        wait_child(children[i]);
      }
    }
    return status;
  }

  close(start[0]);
  close(result_pipe[1]);
  if (write_all(start[1], start_bytes, sizeof(start_bytes)) < 0) {
    status = report_failure("start concurrent bind children failed", errno);
  }
  close(start[1]);
  if (status == 0 && read_all(result_pipe[0], results, sizeof(results)) < 0) {
    status = report_failure("concurrent bind children did not report results",
                            errno);
  } else if (status == 0) {
    for (size_t i = 0; i < 2; i++) {
      if (results[i].result == 0) {
        success_count++;
      } else if (results[i].error == EADDRINUSE) {
        in_use_count++;
      }
    }
    if (success_count != 1 || in_use_count != 1) {
      status = report_failure(
          "concurrent same-type binds must yield one success and one "
          "EADDRINUSE",
          0);
    }
  }
  if (write_all(release[1], release_bytes, sizeof(release_bytes)) < 0) {
    status = report_failure("release concurrent bind winners failed", errno);
  }
  close(release[0]);
  for (size_t i = 0; i < 2; i++) {
    if (wait_child(children[i]) < 0) {
      status = -1;
    }
  }
  close(result_pipe[0]);
  close(release[1]);
  if (status < 0 ||
      expect_bind(
          type, &address, length, 0,
          "address must be reusable after concurrent bind winner closes") < 0) {
    return -1;
  }
  printf("PASS concurrent same-address binds (%s)\n", kind);
  return 0;
}

static void concurrent_result_pipe_child(int start_read, int result_write,
                                         int release_read, int report_result,
                                         const struct sockaddr_un* address,
                                         socklen_t length) {
  struct bind_result result = {.result = -1, .error = 0};
  char byte;
  int fd = -1;

  if (read_all(start_read, &byte, 1) < 0) {
    _exit(1);
  }
  close(start_read);
  if (!report_result) {
    if (close(result_write) < 0) {
      _exit(1);
    }
    close(release_read);
    _exit(0);
  }

  fd = socket(AF_UNIX, SOCK_DGRAM, 0);
  if (fd < 0) {
    result.error = errno;
  } else if (bind(fd, (const struct sockaddr*)address, length) == 0) {
    result.result = 0;
  } else {
    result.error = errno;
  }
  if (write_all(result_write, &result, sizeof(result)) < 0 ||
      close(result_write) < 0) {
    _exit(1);
  }
  if (result.result == 0 && read_all(release_read, &byte, 1) < 0) {
    _exit(1);
  }
  close(release_read);
  if (fd >= 0 && close(fd) < 0) {
    _exit(1);
  }
  _exit(result.result == 0 ? 0 : 1);
}

static int test_concurrent_bind_result_pipe_eof(void) {
  struct sockaddr_un address;
  struct bind_result result;
  socklen_t length;
  int start[2], result_pipe[2], release[2];
  pid_t children[2] = {-1, -1};
  char start_bytes[2] = {'G', 'G'};
  char release_byte = 'R';
  char extra;
  ssize_t received;
  int status = 0;

  if (make_address(&address, &length) < 0) {
    return -1;
  }
  if (pipe(start) < 0 || pipe(result_pipe) < 0 || pipe(release) < 0) {
    return report_failure("pipe for result EOF regression failed", errno);
  }
  for (size_t i = 0; i < 2; i++) {
    children[i] = fork();
    if (children[i] < 0) {
      status = report_failure("fork for result EOF regression failed", errno);
      break;
    }
    if (children[i] == 0) {
      close(start[1]);
      close(result_pipe[0]);
      close(release[1]);
      concurrent_result_pipe_child(start[0], result_pipe[1], release[0], i == 1,
                                   &address, length);
    }
  }
  if (children[0] < 0 || children[1] < 0) {
    close(start[1]);
    close(start[0]);
    close(result_pipe[0]);
    close(result_pipe[1]);
    close(release[0]);
    close(release[1]);
    for (size_t i = 0; i < 2; i++) {
      if (children[i] > 0) {
        wait_child(children[i]);
      }
    }
    return status;
  }

  close(start[0]);
  close(result_pipe[1]);
  if (write_all(start[1], start_bytes, sizeof(start_bytes)) < 0) {
    status = report_failure("start result EOF children failed", errno);
  }
  close(start[1]);
  if (status == 0 && read_all(result_pipe[0], &result, sizeof(result)) < 0) {
    status = report_failure("successful child did not report its bind", errno);
  }
  if (status == 0 && result.result != 0) {
    status = report_failure("result EOF child failed to bind", result.error);
  }
  if (status == 0) {
    do {
      received = read(result_pipe[0], &extra, 1);
    } while (received < 0 && errno == EINTR);
    if (received != 0) {
      status = report_failure(
          "result pipe must reach EOF after a child exits before reporting",
          received < 0 ? errno : 0);
    }
  }
  if (write_all(release[1], &release_byte, 1) < 0) {
    status = report_failure("release result EOF winner failed", errno);
  }
  close(release[0]);
  for (size_t i = 0; i < 2; i++) {
    if (wait_child(children[i]) < 0) {
      status = -1;
    }
  }
  close(result_pipe[0]);
  close(release[1]);
  if (status < 0 ||
      expect_bind(SOCK_DGRAM, &address, length, 0,
                  "address must be reusable after result EOF winner exits") <
          0) {
    return -1;
  }
  printf("PASS concurrent bind result pipe closes after child failure\n");
  return 0;
}

static int test_type_separation(void) {
  struct sockaddr_un address;
  socklen_t length;
  int stream, datagram, stream_rebound, datagram_rebound;

  if (make_address(&address, &length) < 0) {
    return -1;
  }
  stream = bind_open(SOCK_STREAM, &address, length);
  if (stream < 0) {
    return -1;
  }
  datagram = bind_open(SOCK_DGRAM, &address, length);
  if (datagram < 0) {
    close(stream);
    return -1;
  }
  if (close_checked(stream, "close stream socket failed") < 0 ||
      expect_bind(SOCK_DGRAM, &address, length, EADDRINUSE,
                  "closing stream must not clear an active datagram binding") <
          0) {
    close(datagram);
    return -1;
  }
  stream_rebound = bind_open(SOCK_STREAM, &address, length);
  if (stream_rebound < 0) {
    close(datagram);
    return -1;
  }
  if (close_checked(datagram, "close datagram socket failed") < 0 ||
      expect_bind(SOCK_STREAM, &address, length, EADDRINUSE,
                  "closing datagram must not clear an active stream binding") <
          0) {
    close(stream_rebound);
    return -1;
  }
  datagram_rebound = bind_open(SOCK_DGRAM, &address, length);
  if (datagram_rebound < 0) {
    close(stream_rebound);
    return -1;
  }
  if (close_checked(stream_rebound, "close rebound stream socket failed") < 0 ||
      expect_bind(SOCK_DGRAM, &address, length, EADDRINUSE,
                  "closing stream must preserve a rebound datagram binding") <
          0 ||
      close_checked(datagram_rebound, "close rebound datagram socket failed") <
          0 ||
      expect_bind(SOCK_STREAM, &address, length, 0,
                  "stream address must be reusable after both types close") <
          0 ||
      expect_bind(SOCK_DGRAM, &address, length, 0,
                  "datagram address must be reusable after both types close") <
          0) {
    return -1;
  }
  printf(
      "PASS stream/datagram bindings share names without clearing each "
      "other\n");
  return 0;
}

static void* return_from_thread(void* unused) {
  (void)unused;
  return NULL;
}

static int test_shared_clone_files(void) {
  struct sockaddr_un address;
  socklen_t length;
  int stream_fd, datagram_fd;
  int error;
  pthread_t thread;

  if (make_address(&address, &length) < 0) {
    return -1;
  }
  stream_fd = bind_open(SOCK_STREAM, &address, length);
  if (stream_fd < 0) {
    return -1;
  }
  datagram_fd = bind_open(SOCK_DGRAM, &address, length);
  if (datagram_fd < 0) {
    close(stream_fd);
    return -1;
  }
  error = pthread_create(&thread, NULL, return_from_thread, NULL);
  if (error != 0) {
    close(stream_fd);
    close(datagram_fd);
    return report_failure("pthread_create for CLONE_FILES test failed", error);
  }
  error = pthread_join(thread, NULL);
  if (error != 0) {
    close(stream_fd);
    close(datagram_fd);
    return report_failure("pthread_join for CLONE_FILES test failed", error);
  }
  if (expect_bind(SOCK_STREAM, &address, length, EADDRINUSE,
                  "exiting a shared-table member must preserve stream fd") <
          0 ||
      expect_bind(SOCK_DGRAM, &address, length, EADDRINUSE,
                  "exiting a shared-table member must preserve datagram fd") <
          0) {
    close(stream_fd);
    close(datagram_fd);
    return -1;
  }
  if (close_checked(stream_fd, "close shared stream fd failed") < 0 ||
      close_checked(datagram_fd, "close shared datagram fd failed") < 0 ||
      expect_bind(SOCK_STREAM, &address, length, 0,
                  "stream binding must release after its shared fd closes") <
          0 ||
      expect_bind(SOCK_DGRAM, &address, length, 0,
                  "datagram binding must release after its shared fd closes") <
          0) {
    return -1;
  }
  printf("PASS CLONE_FILES table survives member exit (stream/datagram)\n");
  return 0;
}

static int test_pidfd_getfd_lifetime(void) {
  struct sockaddr_un address;
  socklen_t length;
  int fd_report[2], release[2];
  int target_fd = -1, pidfd = -1, duplicate = -1;
  int status = 0;
  int result_errno;
  long result;
  char byte;
  pid_t child;

  if (make_address(&address, &length) < 0) {
    return -1;
  }
  if (pipe(fd_report) < 0 || pipe(release) < 0) {
    return report_failure("pipe for pidfd_getfd test failed", errno);
  }
  child = fork();
  if (child < 0) {
    close(fd_report[0]);
    close(fd_report[1]);
    close(release[0]);
    close(release[1]);
    return report_failure("fork for pidfd_getfd test failed", errno);
  }
  if (child == 0) {
    int socket_fd;

    close(fd_report[0]);
    close(release[1]);
    socket_fd = bind_open(SOCK_DGRAM, &address, length);
    if (socket_fd < 0 ||
        write_all(fd_report[1], &socket_fd, sizeof(socket_fd)) < 0 ||
        read_all(release[0], &byte, 1) < 0) {
      _exit(1);
    }
    _exit(0);
  }

  close(fd_report[1]);
  if (read_all(fd_report[0], &target_fd, sizeof(target_fd)) < 0) {
    status = report_failure("child did not report its bound socket fd", errno);
  }
  if (status == 0) {
    pidfd = (int)syscall(SYS_pidfd_open, child, 0);
    if (pidfd < 0) {
      status = report_failure("pidfd_open for live child failed", errno);
    }
  }
  if (pidfd >= 0) {
    errno = 0;
    result = syscall(SYS_pidfd_getfd, pidfd, 999, 0);
    result_errno = errno;
    if (result != -1 || result_errno != EBADF) {
      if (result >= 0) {
        close((int)result);
      }
      status = report_failure("pidfd_getfd for an unused fd must return EBADF",
                              result >= 0 ? 0 : result_errno);
    }
    if (target_fd >= 0) {
      errno = 0;
      result = syscall(SYS_pidfd_getfd, pidfd, target_fd, 0);
      if (result < 0) {
        status = report_failure("pidfd_getfd for live child fd failed", errno);
      } else {
        duplicate = (int)result;
      }
    }
  }
  if (write_all(release[1], "R", 1) < 0) {
    status = report_failure("release pidfd child failed", errno);
  }
  if (wait_child(child) < 0) {
    status = -1;
  }
  if (pidfd >= 0 && target_fd >= 0) {
    errno = 0;
    result = syscall(SYS_pidfd_getfd, pidfd, target_fd, 0);
    result_errno = errno;
    if (result != -1 || result_errno != ESRCH) {
      if (result >= 0) {
        close((int)result);
      }
      status =
          report_failure("pidfd_getfd for an exited child must return ESRCH",
                         result >= 0 ? 0 : result_errno);
    }
  }
  if (duplicate >= 0) {
    if (expect_bind(SOCK_DGRAM, &address, length, EADDRINUSE,
                    "pidfd_getfd reference must keep the binding active") < 0) {
      status = -1;
    }
    if (close_checked(duplicate, "close pidfd_getfd duplicate failed") < 0) {
      status = -1;
    } else {
      duplicate = -1;
      if (expect_bind(SOCK_DGRAM, &address, length, 0,
                      "binding must release after pidfd duplicate closes") <
          0) {
        status = -1;
      }
    }
  }
  if (duplicate >= 0) {
    close(duplicate);
  }
  if (pidfd >= 0 && close_checked(pidfd, "close pidfd failed") < 0) {
    status = -1;
  }
  close(fd_report[0]);
  close(release[0]);
  close(release[1]);
  if (status < 0) {
    return -1;
  }
  printf("PASS pidfd_getfd live/invalid/exit lifetime semantics\n");
  return 0;
}

static int test_procfs_fd_dir_after_exit(void) {
  int ready[2], release[2];
  int status = 0;
  char path[64];
  char byte;
  pid_t child;
  DIR* fd_dir = NULL;
  struct dirent* entry;

  if (pipe(ready) < 0 || pipe(release) < 0) {
    return report_failure("pipe for procfs fd directory test failed", errno);
  }
  child = fork();
  if (child < 0) {
    close(ready[0]);
    close(ready[1]);
    close(release[0]);
    close(release[1]);
    return report_failure("fork for procfs fd directory test failed", errno);
  }
  if (child == 0) {
    close(ready[0]);
    close(release[1]);
    if (write_all(ready[1], "R", 1) < 0 || read_all(release[0], &byte, 1) < 0) {
      _exit(1);
    }
    _exit(0);
  }

  close(ready[1]);
  if (read_all(ready[0], &byte, 1) < 0) {
    status =
        report_failure("child did not stay alive for procfs lookup", errno);
  } else if (snprintf(path, sizeof(path), "/proc/%d/fd", (int)child) < 0) {
    status = report_failure("format procfs fd path failed", 0);
  } else {
    fd_dir = opendir(path);
    if (fd_dir == NULL) {
      status =
          report_failure("open live child's procfs fd directory failed", errno);
    }
  }
  if (write_all(release[1], "R", 1) < 0) {
    status = report_failure("release procfs child failed", errno);
  }
  if (wait_child(child) < 0) {
    status = -1;
  }
  if (fd_dir != NULL) {
    rewinddir(fd_dir);
    errno = 0;
    while ((entry = readdir(fd_dir)) != NULL) {
      if (strcmp(entry->d_name, ".") != 0 && strcmp(entry->d_name, "..") != 0) {
        status =
            report_failure("exited task still exposes procfs fd entries", 0);
        break;
      }
      errno = 0;
    }
    if (errno != 0) {
      status = report_failure("read exited child's procfs fd directory failed",
                              errno);
    }
    if (closedir(fd_dir) < 0) {
      status = report_failure("close procfs fd directory failed", errno);
    }
  }
  close(ready[0]);
  close(release[0]);
  close(release[1]);
  if (status < 0) {
    return -1;
  }
  printf("PASS procfs fd directory empties when task exits\n");
  return 0;
}

#define SLOT_CLEANUP_THREADS 8
#define SLOT_CLEANUP_ITERATIONS 32

struct slot_cleanup_shared {
  struct sockaddr_un address;
  socklen_t length;
  pthread_mutex_t start_mutex;
  pthread_cond_t start_condition;
  int start;
};

struct slot_cleanup_argument {
  struct slot_cleanup_shared* shared;
  int error;
};

static void* churn_abstract_slot(void* opaque) {
  struct slot_cleanup_argument* argument = opaque;
  struct slot_cleanup_shared* shared = argument->shared;
  int sync_error = pthread_mutex_lock(&shared->start_mutex);

  if (sync_error != 0) {
    argument->error = sync_error;
    return NULL;
  }
  while (!shared->start) {
    sync_error =
        pthread_cond_wait(&shared->start_condition, &shared->start_mutex);
    if (sync_error != 0) {
      argument->error = sync_error;
      pthread_mutex_unlock(&shared->start_mutex);
      return NULL;
    }
  }
  pthread_mutex_unlock(&shared->start_mutex);

  for (int iteration = 0; iteration < SLOT_CLEANUP_ITERATIONS; iteration++) {
    int fd = socket(AF_UNIX, SOCK_DGRAM, 0);
    int bind_result, bind_error;

    if (fd < 0) {
      argument->error = errno;
      break;
    }
    bind_result =
        bind(fd, (const struct sockaddr*)&shared->address, shared->length);
    bind_error = bind_result < 0 ? errno : 0;
    if (close(fd) < 0) {
      argument->error = errno;
      break;
    }
    if (bind_error != 0 && bind_error != EADDRINUSE) {
      argument->error = bind_error;
      break;
    }
  }
  return NULL;
}

static int test_concurrent_abstract_slot_cleanup(void) {
  struct slot_cleanup_shared shared;
  struct slot_cleanup_argument arguments[SLOT_CLEANUP_THREADS] = {0};
  pthread_t threads[SLOT_CLEANUP_THREADS];
  size_t created = 0;
  int status = 0;
  int sync_error;
  int fd, connect_result, connect_error;

  if (make_address(&shared.address, &shared.length) < 0) {
    return -1;
  }
  shared.start = 0;
  sync_error = pthread_mutex_init(&shared.start_mutex, NULL);
  if (sync_error != 0) {
    return report_failure("initialize slot cleanup mutex failed", sync_error);
  }
  sync_error = pthread_cond_init(&shared.start_condition, NULL);
  if (sync_error != 0) {
    pthread_mutex_destroy(&shared.start_mutex);
    return report_failure("initialize slot cleanup condition failed",
                          sync_error);
  }

  for (size_t i = 0; i < SLOT_CLEANUP_THREADS; i++) {
    int thread_error;
    arguments[i].shared = &shared;
    thread_error =
        pthread_create(&threads[i], NULL, churn_abstract_slot, &arguments[i]);
    if (thread_error != 0) {
      status =
          report_failure("create slot cleanup worker failed", thread_error);
      break;
    }
    created++;
  }
  sync_error = pthread_mutex_lock(&shared.start_mutex);
  if (sync_error != 0) {
    status = report_failure("lock slot cleanup start mutex failed", sync_error);
  } else {
    shared.start = 1;
    sync_error = pthread_cond_broadcast(&shared.start_condition);
    if (sync_error != 0) {
      status =
          report_failure("release slot cleanup workers failed", sync_error);
    }
    pthread_mutex_unlock(&shared.start_mutex);
  }
  for (size_t i = 0; i < created; i++) {
    int thread_error = pthread_join(threads[i], NULL);
    if (thread_error != 0) {
      status = report_failure("join slot cleanup worker failed", thread_error);
    } else if (arguments[i].error != 0) {
      status = report_failure("slot cleanup worker failed", arguments[i].error);
    }
  }
  if (pthread_cond_destroy(&shared.start_condition) != 0 ||
      pthread_mutex_destroy(&shared.start_mutex) != 0) {
    status = report_failure("destroy slot cleanup synchronization failed", 0);
  }
  if (status < 0) {
    return -1;
  }

  fd = new_socket(SOCK_STREAM);
  if (fd < 0) {
    return -1;
  }
  errno = 0;
  connect_result =
      connect(fd, (const struct sockaddr*)&shared.address, shared.length);
  connect_error = errno;
  if (close_checked(fd, "close empty-slot probe socket failed") < 0) {
    status = -1;
  }
  if (connect_result != -1 || connect_error != ENOENT) {
    status = report_failure(
        "concurrent final closes must delete the empty abstract slot",
        connect_result < 0 ? connect_error : 0);
  }
  if (status < 0 ||
      expect_bind(SOCK_DGRAM, &shared.address, shared.length, 0,
                  "abstract name must be reusable after concurrent cleanup") <
          0) {
    return -1;
  }
  printf("PASS bounded concurrent abstract slot deletion and reuse\n");
  return 0;
}

struct rights_close_state {
  int fd;
  atomic_int start;
  int close_error;
};

static void* close_rights_socket(void* opaque) {
  struct rights_close_state* state = opaque;

  while (atomic_load_explicit(&state->start, memory_order_acquire) == 0) {
  }
  if (close(state->fd) < 0) {
    state->close_error = errno;
  }
  return NULL;
}

static int test_sendmsg_scm_rights_close_stress(void) {
  struct sockaddr_un destination;
  socklen_t destination_length;
  int stream_fd, sender_fd, status = 0;
  char payload = 'x';
  struct iovec iov = {.iov_base = &payload, .iov_len = sizeof(payload)};

  if (make_address(&destination, &destination_length) < 0) {
    return -1;
  }
  stream_fd = bind_open(SOCK_STREAM, &destination, destination_length);
  if (stream_fd < 0) {
    return -1;
  }
  sender_fd = new_socket(SOCK_DGRAM);
  if (sender_fd < 0) {
    close(stream_fd);
    return -1;
  }
  printf(
      "RUN bounded SCM_RIGHTS close/sendmsg stress; interleaving is not "
      "asserted\n");

  for (int attempt = 0; attempt < 32; attempt++) {
    struct sockaddr_un carried_address;
    socklen_t carried_length;
    struct rights_close_state state;
    struct msghdr message;
    struct cmsghdr* header;
    union {
      struct cmsghdr alignment;
      unsigned char bytes[CMSG_SPACE(sizeof(int))];
    } control;
    pthread_t closer;
    int target_fd, send_result, send_error, thread_error;

    if (make_address(&carried_address, &carried_length) < 0) {
      status = -1;
      break;
    }
    target_fd = bind_open(SOCK_DGRAM, &carried_address, carried_length);
    if (target_fd < 0) {
      status = -1;
      break;
    }
    memset(&message, 0, sizeof(message));
    memset(&control, 0, sizeof(control));
    message.msg_name = &destination;
    message.msg_namelen = destination_length;
    message.msg_iov = &iov;
    message.msg_iovlen = 1;
    message.msg_control = control.bytes;
    message.msg_controllen = sizeof(control.bytes);
    header = CMSG_FIRSTHDR(&message);
    if (header == NULL) {
      close(target_fd);
      status = report_failure("SCM_RIGHTS control header allocation failed", 0);
      break;
    }
    header->cmsg_level = SOL_SOCKET;
    header->cmsg_type = SCM_RIGHTS;
    header->cmsg_len = CMSG_LEN(sizeof(target_fd));
    memcpy(CMSG_DATA(header), &target_fd, sizeof(target_fd));

    state.fd = target_fd;
    state.close_error = 0;
    atomic_init(&state.start, 0);
    thread_error = pthread_create(&closer, NULL, close_rights_socket, &state);
    if (thread_error != 0) {
      close(target_fd);
      status =
          report_failure("create SCM_RIGHTS close worker failed", thread_error);
      break;
    }
    atomic_store_explicit(&state.start, 1, memory_order_release);
    errno = 0;
    send_result = sendmsg(sender_fd, &message, 0);
    send_error = errno;
    thread_error = pthread_join(closer, NULL);
    if (thread_error != 0) {
      status =
          report_failure("join SCM_RIGHTS close worker failed", thread_error);
      break;
    }
    if (state.close_error != 0) {
      status = report_failure("close SCM_RIGHTS socket worker failed",
                              state.close_error);
      break;
    }
    if (send_result != -1 || (send_error != ENOTCONN && send_error != EBADF)) {
      status = report_failure(
          "SCM_RIGHTS send to stream-only name must report ENOTCONN or EBADF",
          send_result < 0 ? send_error : 0);
      break;
    }
    if (expect_bind(SOCK_DGRAM, &carried_address, carried_length, 0,
                    "SCM_RIGHTS stress must release the closed socket") < 0) {
      status = -1;
      break;
    }
  }

  if (close_checked(sender_fd, "close SCM_RIGHTS stress sender failed") < 0) {
    status = -1;
  }
  if (close_checked(stream_fd, "close SCM_RIGHTS stress stream failed") < 0) {
    status = -1;
  }
  if (status < 0) {
    return -1;
  }
  printf(
      "PASS bounded SCM_RIGHTS consumer and final-reference rebind stress "
      "(exact close interleaving unproven)\n");
  return 0;
}

int main(void) {
  setvbuf(stdout, NULL, _IONBF, 0);
  for (size_t i = 0; i < 2; i++) {
    int type = i == 0 ? SOCK_STREAM : SOCK_DGRAM;
    const char* kind = i == 0 ? "stream" : "datagram";

    if (test_same_process_last_reference(type, kind) < 0 ||
        test_cross_process_last_reference(type, kind) < 0 ||
        test_concurrent_bind(type, kind) < 0) {
      return 1;
    }
  }
  if (test_concurrent_bind_result_pipe_eof() < 0 ||
      test_concurrent_abstract_slot_cleanup() < 0 ||
      test_sendmsg_scm_rights_close_stress() < 0 ||
      test_type_separation() < 0 || test_shared_clone_files() < 0 ||
      test_pidfd_getfd_lifetime() < 0 || test_procfs_fd_dir_after_exit() < 0) {
    return 1;
  }
  printf("PASS all abstract socket lifetime regressions\n");
  return 0;
}
