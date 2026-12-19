#define _GNU_SOURCE

#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <poll.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <unistd.h>

#define PIPE_CAPACITY PIPE_BUF
#define RECORD_SIZE 512
#define RECORD_COUNT 32
#define READ_CHUNK 8
#define SCHEDULER_PROBES 64

static int fail(const char* case_name, const char* reason) {
  fprintf(stderr, "PIPE_ATOMICITY_FAIL case=%s reason=%s errno=%d\n", case_name,
          reason, errno);
  return -1;
}

static int report_pass(const char* case_name) {
  printf("PIPE_ATOMICITY_PASS case=%s\n", case_name);
  return 0;
}

static int make_pipe(int flags, int capacity, int fds[2]) {
  if (pipe2(fds, flags) < 0) {
    return -1;
  }
  if (fcntl(fds[0], F_SETPIPE_SZ, capacity) < 0 ||
      fcntl(fds[0], F_GETPIPE_SZ) != capacity) {
    close(fds[0]);
    close(fds[1]);
    return -1;
  }
  return 0;
}

static int write_once_exact(int fd, const void* buf, size_t len,
                            const char* case_name) {
  ssize_t n = write(fd, buf, len);
  if (n != (ssize_t)len) {
    fprintf(stderr,
            "PIPE_ATOMICITY_FAIL case=%s reason=write returned %ld for %zu "
            "bytes errno=%d\n",
            case_name, (long)n, len, errno);
    return -1;
  }
  return 0;
}

static int read_exact(int fd, void* buf, size_t len, size_t chunk,
                      const char* case_name) {
  size_t done = 0;
  while (done < len) {
    size_t request = len - done;
    if (request > chunk) {
      request = chunk;
    }
    ssize_t n = read(fd, (char*)buf + done, request);
    if (n < 0 && errno == EINTR) {
      continue;
    }
    if (n <= 0) {
      fprintf(stderr,
              "PIPE_ATOMICITY_FAIL case=%s reason=read returned %ld after "
              "%zu/%zu bytes errno=%d\n",
              case_name, (long)n, done, len, errno);
      return -1;
    }
    done += (size_t)n;
    if (chunk <= READ_CHUNK) {
      sched_yield();
    }
  }
  return 0;
}

struct writer_args {
  int fd;
  char value;
  pthread_barrier_t* start;
  int error;
};

static void* write_records(void* opaque) {
  struct writer_args* args = opaque;
  char record[RECORD_SIZE];
  memset(record, args->value, sizeof(record));

  int barrier_status = pthread_barrier_wait(args->start);
  if (barrier_status != 0 && barrier_status != PTHREAD_BARRIER_SERIAL_THREAD) {
    args->error = barrier_status;
    return NULL;
  }

  for (int i = 0; i < RECORD_COUNT; i++) {
    ssize_t n = write(args->fd, record, sizeof(record));
    if (n != (ssize_t)sizeof(record)) {
      args->error = n < 0 ? errno : EIO;
      return NULL;
    }
  }
  return NULL;
}

static int test_blocking_atomicity(void) {
  const char* case_name = "blocking_two_writer_atomicity";
  int fds[2];
  if (make_pipe(0, PIPE_CAPACITY, fds) < 0) {
    return fail(case_name, "pipe setup failed");
  }

  char filler[PIPE_CAPACITY];
  memset(filler, 'F', sizeof(filler));
  size_t filler_len = sizeof(filler) - RECORD_SIZE / 4;
  if (write_once_exact(fds[1], filler, filler_len, case_name) < 0) {
    return -1;
  }

  pthread_barrier_t start;
  if (pthread_barrier_init(&start, NULL, 3) != 0) {
    return fail(case_name, "barrier init failed");
  }
  struct writer_args writers[2] = {
      {.fd = fds[1], .value = 'A', .start = &start},
      {.fd = fds[1], .value = 'B', .start = &start},
  };
  pthread_t threads[2];
  if (pthread_create(&threads[0], NULL, write_records, &writers[0]) != 0 ||
      pthread_create(&threads[1], NULL, write_records, &writers[1]) != 0) {
    return fail(case_name, "writer creation failed");
  }
  int barrier_status = pthread_barrier_wait(&start);
  if (barrier_status != 0 && barrier_status != PTHREAD_BARRIER_SERIAL_THREAD) {
    return fail(case_name, "barrier wait failed");
  }

  int partial_before_read = 0;
  int queued = -1;
  for (int i = 0; i < SCHEDULER_PROBES; i++) {
    if (ioctl(fds[0], FIONREAD, &queued) < 0) {
      return fail(case_name, "FIONREAD before reader start failed");
    }
    if (queued != (int)filler_len) {
      partial_before_read = 1;
      break;
    }
    sched_yield();
  }

  char filler_read[sizeof(filler)];
  if (read_exact(fds[0], filler_read, filler_len, READ_CHUNK, case_name) < 0) {
    return -1;
  }
  if (memcmp(filler_read, filler, filler_len) != 0) {
    return fail(case_name, "writer data appeared before the filler ended");
  }

  enum { OUTPUT_SIZE = RECORD_SIZE * RECORD_COUNT * 2 };
  static char output[OUTPUT_SIZE];
  if (read_exact(fds[0], output, sizeof(output), 97, case_name) < 0) {
    return -1;
  }
  int interleaved = 0;
  for (size_t offset = 0; offset < sizeof(output); offset += RECORD_SIZE) {
    char value = output[offset];
    if (value != 'A' && value != 'B') {
      interleaved = 1;
      break;
    }
    for (size_t i = 1; i < RECORD_SIZE; i++) {
      if (output[offset + i] != value) {
        interleaved = 1;
        break;
      }
    }
    if (interleaved) {
      break;
    }
  }

  int writer_error = 0;
  for (int i = 0; i < 2; i++) {
    pthread_join(threads[i], NULL);
    writer_error |= writers[i].error;
  }
  pthread_barrier_destroy(&start);
  close(fds[0]);
  close(fds[1]);
  if (writer_error != 0) {
    errno = writer_error;
    return fail(case_name, "writer did not complete each record");
  }
  if (partial_before_read) {
    return fail(case_name,
                "a partial record was queued before the reader started");
  }
  if (interleaved) {
    return fail(case_name, "a short write record was interleaved");
  }
  return report_pass(case_name);
}

static int test_nonblocking_writes(void) {
  const char* case_name = "nonblocking_short_write_atomicity";
  int fds[2];
  if (make_pipe(O_NONBLOCK, PIPE_CAPACITY, fds) < 0) {
    return fail(case_name, "pipe setup failed");
  }

  char filler[PIPE_CAPACITY];
  memset(filler, 'F', sizeof(filler));
  size_t filler_len = sizeof(filler) - RECORD_SIZE / 4;
  if (write_once_exact(fds[1], filler, filler_len, case_name) < 0) {
    return -1;
  }
  char record[RECORD_SIZE];
  memset(record, 'N', sizeof(record));

  errno = 0;
  ssize_t n = write(fds[1], record, sizeof(record));
  if (n != -1 || (errno != EAGAIN && errno != EWOULDBLOCK)) {
    fprintf(stderr,
            "PIPE_ATOMICITY_FAIL case=%s reason=expected EAGAIN without a "
            "partial record, got %ld errno=%d\n",
            case_name, (long)n, errno);
    close(fds[0]);
    close(fds[1]);
    return -1;
  }
  int queued = -1;
  if (ioctl(fds[0], FIONREAD, &queued) < 0 || queued != (int)filler_len) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "failed nonblocking write changed the queued bytes");
  }
  report_pass("nonblocking_insufficient_space_eagain_no_partial");

  char drained[PIPE_CAPACITY];
  if (read_exact(fds[0], drained, filler_len, filler_len, case_name) < 0 ||
      memcmp(drained, filler, filler_len) != 0) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "failed to drain the original pipe contents");
  }
  if (write_once_exact(fds[1], record, sizeof(record), case_name) < 0) {
    close(fds[0]);
    close(fds[1]);
    return -1;
  }
  char observed[RECORD_SIZE];
  if (read_exact(fds[0], observed, sizeof(observed), sizeof(observed),
                 case_name) < 0 ||
      memcmp(observed, record, sizeof(record)) != 0) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "sufficient-space short write bytes did not match");
  }

  close(fds[0]);
  close(fds[1]);
  return report_pass("nonblocking_sufficient_space_full_write");
}

static int test_large_nonblocking_short_write(void) {
  const char* case_name = "large_nonblocking_short_write";
  const int capacity = PIPE_BUF * 2;
  int fds[2];
  if (make_pipe(O_NONBLOCK, capacity, fds) < 0) {
    return fail(case_name, "pipe setup failed");
  }

  char filler[PIPE_BUF * 2];
  memset(filler, 'F', sizeof(filler));
  size_t filler_len = PIPE_BUF;
  if (write_once_exact(fds[1], filler, filler_len, case_name) < 0) {
    return -1;
  }

  char large[PIPE_BUF * 3];
  memset(large, 'L', sizeof(large));
  errno = 0;
  ssize_t n = write(fds[1], large, sizeof(large));
  if (n < 0 && (errno == EAGAIN || errno == EWOULDBLOCK)) {
    int queued = -1;
    if (ioctl(fds[0], FIONREAD, &queued) < 0 || queued != (int)filler_len) {
      close(fds[0]);
      close(fds[1]);
      return fail(case_name, "EAGAIN write changed the queued bytes");
    }
    close(fds[0]);
    close(fds[1]);
    return report_pass("large_nonblocking_eagain_allowed");
  }
  if (n <= 0 || n >= (ssize_t)sizeof(large) || n > PIPE_BUF) {
    fprintf(stderr,
            "PIPE_ATOMICITY_FAIL case=%s reason=expected EAGAIN or a valid "
            "short write, got %ld errno=%d\n",
            case_name, (long)n, errno);
    close(fds[0]);
    close(fds[1]);
    return -1;
  }

  char drained_filler[PIPE_BUF];
  char observed[PIPE_BUF];
  if (read_exact(fds[0], drained_filler, filler_len, filler_len, case_name) <
          0 ||
      read_exact(fds[0], observed, (size_t)n, (size_t)n, case_name) < 0) {
    close(fds[0]);
    close(fds[1]);
    return -1;
  }
  if (memcmp(drained_filler, filler, filler_len) != 0 ||
      memcmp(observed, large, (size_t)n) != 0) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "short write bytes were not preserved in order");
  }
  close(fds[0]);
  close(fds[1]);
  return report_pass(case_name);
}

struct resize_writer_args {
  int fd;
  int notify_fd;
  ssize_t result;
  int error;
};

static void* write_resize_record(void* opaque) {
  struct resize_writer_args* args = opaque;
  char record[RECORD_SIZE];
  memset(record, 'Z', sizeof(record));

  char event = 'R';
  if (write(args->notify_fd, &event, sizeof(event)) != sizeof(event)) {
    args->error = errno ? errno : EIO;
    return NULL;
  }

  errno = 0;
  args->result = write(args->fd, record, sizeof(record));
  args->error = args->result == (ssize_t)sizeof(record) ? 0
                : args->result < 0                      ? errno
                                                        : EIO;
  event = 'D';
  if (write(args->notify_fd, &event, sizeof(event)) != sizeof(event) &&
      args->error == 0) {
    args->error = errno ? errno : EIO;
  }
  return NULL;
}

static int wait_for_writer_event(int fd, char* event, int timeout_ms) {
  struct pollfd pfd = {.fd = fd, .events = POLLIN};
  int ready;
  do {
    ready = poll(&pfd, 1, timeout_ms);
  } while (ready < 0 && errno == EINTR);
  if (ready <= 0) {
    return ready;
  }

  ssize_t n;
  do {
    n = read(fd, event, 1);
  } while (n < 0 && errno == EINTR);
  return n == 1 ? 1 : -1;
}

static int test_resize_wakes_blocked_writer(void) {
  const char* case_name = "resize_wakes_blocked_writer";
  int fds[2];
  int notify_fds[2];
  if (make_pipe(0, PIPE_CAPACITY, fds) < 0) {
    return fail(case_name, "pipe setup failed");
  }
  if (pipe2(notify_fds, 0) < 0) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "notification pipe setup failed");
  }
  if (signal(SIGPIPE, SIG_IGN) == SIG_ERR) {
    close(fds[0]);
    close(fds[1]);
    close(notify_fds[0]);
    close(notify_fds[1]);
    return fail(case_name, "failed to ignore SIGPIPE");
  }

  char filler[PIPE_CAPACITY];
  memset(filler, 'F', sizeof(filler));
  size_t filler_len = sizeof(filler) - RECORD_SIZE / 4;
  if (write_once_exact(fds[1], filler, filler_len, case_name) < 0) {
    return -1;
  }

  struct resize_writer_args args = {
      .fd = fds[1],
      .notify_fd = notify_fds[1],
  };
  pthread_t writer;
  if (pthread_create(&writer, NULL, write_resize_record, &args) != 0) {
    close(fds[0]);
    close(fds[1]);
    close(notify_fds[0]);
    close(notify_fds[1]);
    return fail(case_name, "writer creation failed");
  }

  char event = 0;
  if (wait_for_writer_event(notify_fds[0], &event, 2000) != 1 || event != 'R') {
    close(fds[0]);
    pthread_join(writer, NULL);
    close(fds[1]);
    close(notify_fds[0]);
    close(notify_fds[1]);
    return fail(case_name, "writer did not reach the write call");
  }

  int partial_before_resize = 0;
  for (int i = 0; i < SCHEDULER_PROBES * 16; i++) {
    int queued = -1;
    if (ioctl(fds[0], FIONREAD, &queued) < 0) {
      close(fds[0]);
      pthread_join(writer, NULL);
      close(fds[1]);
      close(notify_fds[0]);
      close(notify_fds[1]);
      return fail(case_name, "FIONREAD before resize failed");
    }
    if (queued != (int)filler_len) {
      partial_before_resize = 1;
      break;
    }
    int event_status = wait_for_writer_event(notify_fds[0], &event, 0);
    if (event_status < 0) {
      close(fds[0]);
      pthread_join(writer, NULL);
      close(fds[1]);
      close(notify_fds[0]);
      close(notify_fds[1]);
      return fail(case_name, "writer notification failed before resize");
    }
    if (event_status > 0) {
      pthread_join(writer, NULL);
      close(fds[0]);
      close(fds[1]);
      close(notify_fds[0]);
      close(notify_fds[1]);
      return fail(case_name, "short write completed before capacity increase");
    }
    sched_yield();
  }

  if (fcntl(fds[0], F_SETPIPE_SZ, PIPE_CAPACITY * 2) < 0 ||
      fcntl(fds[0], F_GETPIPE_SZ) != PIPE_CAPACITY * 2) {
    close(fds[0]);
    pthread_join(writer, NULL);
    close(fds[1]);
    close(notify_fds[0]);
    close(notify_fds[1]);
    return fail(case_name, "pipe capacity did not grow to two pages");
  }

  int event_status = wait_for_writer_event(notify_fds[0], &event, 2000);
  if (event_status != 1 || event != 'D') {
    close(fds[0]);
    pthread_join(writer, NULL);
    close(fds[1]);
    close(notify_fds[0]);
    close(notify_fds[1]);
    return fail(case_name, "writer was not woken after capacity increase");
  }
  pthread_join(writer, NULL);
  close(notify_fds[0]);
  close(notify_fds[1]);

  int queued = -1;
  if (args.error != 0 || args.result != RECORD_SIZE ||
      ioctl(fds[0], FIONREAD, &queued) < 0 ||
      queued != (int)(filler_len + RECORD_SIZE)) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "resumed writer did not append one complete record");
  }

  errno = 0;
  if (fcntl(fds[0], F_SETPIPE_SZ, PIPE_CAPACITY) != -1 || errno != EBUSY ||
      fcntl(fds[0], F_GETPIPE_SZ) != PIPE_CAPACITY * 2) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "shrink below queued data did not fail with EBUSY");
  }

  char drained[PIPE_CAPACITY];
  char record[RECORD_SIZE];
  if (read_exact(fds[0], drained, filler_len, filler_len, case_name) < 0 ||
      read_exact(fds[0], record, sizeof(record), sizeof(record), case_name) <
          0 ||
      memcmp(drained, filler, filler_len) != 0) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "resized pipe data was not preserved");
  }
  char expected[RECORD_SIZE];
  memset(expected, 'Z', sizeof(expected));
  if (memcmp(record, expected, sizeof(record)) != 0) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "resumed record contents were corrupted");
  }
  if (fcntl(fds[0], F_SETPIPE_SZ, PIPE_CAPACITY) < 0 ||
      fcntl(fds[0], F_GETPIPE_SZ) != PIPE_CAPACITY) {
    close(fds[0]);
    close(fds[1]);
    return fail(case_name, "empty pipe could not be shrunk");
  }
  close(fds[0]);
  close(fds[1]);
  if (partial_before_resize) {
    return fail(case_name, "a partial write was visible before resize");
  }
  return report_pass(case_name);
}

static int test_closed_reader(void) {
  const char* case_name = "closed_reader_epipe";
  int fds[2];
  if (pipe2(fds, 0) < 0) {
    return fail(case_name, "pipe setup failed");
  }
  if (signal(SIGPIPE, SIG_IGN) == SIG_ERR) {
    return fail(case_name, "failed to ignore SIGPIPE");
  }
  close(fds[0]);

  char byte = 'X';
  errno = 0;
  ssize_t n = write(fds[1], &byte, sizeof(byte));
  if (n != -1 || errno != EPIPE) {
    fprintf(
        stderr,
        "PIPE_ATOMICITY_FAIL case=%s reason=expected EPIPE, got %ld errno=%d\n",
        case_name, (long)n, errno);
    close(fds[1]);
    return -1;
  }
  close(fds[1]);
  return report_pass(case_name);
}

int main(void) {
  int failed = 0;
  failed |= test_blocking_atomicity() < 0;
  failed |= test_nonblocking_writes() < 0;
  failed |= test_large_nonblocking_short_write() < 0;
  failed |= test_resize_wakes_blocked_writer() < 0;
  failed |= test_closed_reader() < 0;
  if (failed) {
    return 1;
  }
  puts("PIPE_ATOMICITY_ALL_PASS");
  return 0;
}
