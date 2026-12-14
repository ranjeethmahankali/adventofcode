#define _POSIX_C_SOURCE 200809L  // For clock_gettime.

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "days.h"
#include "harness.h"
#include "util.h"

static char const USAGE[] =
  "Usage: aoc_c [--test] [--bench] [FILTER]...\n"
  "\n"
  "Runs the registered tests and benches. With neither --test nor --bench, runs both.\n"
  "\n"
  "Options:\n"
  "  --test     Run tests\n"
  "  --bench    Run benches\n"
  "  -h, --help Print this help\n"
  "\n"
  "Filters:\n"
  "  A case runs if its name contains any FILTER, e.g. `2026`, `2026_day4` or\n"
  "  `2026_day4_part_1`. With no filters, every case runs.\n";

/** The name shown to users and matched by filters: the day's name, '_', the case's name.
 */
static char const *full_name(char *buf, size_t size, Day const *day, Case const *c)
{
  int const len = snprintf(buf, size, "%s_%s", day->name, c->name);
  REQUIRE_WITH_MSG(len >= 0 && (size_t)len < size, "Case name too long");
  return buf;
}

/** Whether the case's full name contains any of the filters. No filters select
 * everything. */
static bool is_selected(char **filters, size_t n_filters, Day const *day, Case const *c)
{
  if (n_filters == 0)
    return true;
  char name[128];
  full_name(name, sizeof name, day, c);
  for (size_t i = 0; i < n_filters; ++i) {
    if (strstr(name, filters[i]) != NULL)
      return true;
  }
  return false;
}

/** The length of the longest full name among the selected cases, or -1 if none are. */
static int selected_width(char      **filters,
                          size_t      n_filters,
                          Day const  *day,
                          Case const *cases,
                          size_t      n)
{
  int width = -1;
  for (size_t i = 0; i < n; ++i) {
    if (is_selected(filters, n_filters, day, &cases[i])) {
      int const len = (int)(strlen(day->name) + 1 + strlen(cases[i].name));
      if (len > width)
        width = len;
    }
  }
  return width;
}

/**
 * Prints the case's full name padded to `width` and flushes, so that if the case aborts,
 * the error message appears right after the name of the case that caused it.
 */
static void print_name(Day const *day, Case const *c, int width)
{
  char name[128];
  printf("%-*s  ", width, full_name(name, sizeof name, day, c));
  fflush(stdout);
}

/** Runs the selected tests, day by day, printing each name and then PASS. */
static void run_selected_tests(char **filters, size_t n_filters, int width)
{
  printf("\n=============== Tests ===============\n");
  for (size_t d = 0; d < ARRAY_LEN(DAYS); ++d) {
    Day const *day = DAYS[d];
    if (selected_width(filters, n_filters, day, day->tests, day->n_tests) < 0)
      continue;
    if (day->setup)
      day->setup();
    for (size_t i = 0; i < day->n_tests; ++i) {
      Case const *c = &day->tests[i];
      if (!is_selected(filters, n_filters, day, c))
        continue;
      print_name(day, c, width);
      c->run();
      printf("PASS\n");
    }
    if (day->teardown)
      day->teardown();
  }
  printf("\n");
}

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>

static uint64_t now_ns(void)
{
  // Windows has no clock_gettime. Split into seconds and remainder so the multiplication
  // by 1e9 can't overflow.
  static LARGE_INTEGER freq;
  if (freq.QuadPart == 0)
    QueryPerformanceFrequency(&freq);
  LARGE_INTEGER t;
  QueryPerformanceCounter(&t);
  uint64_t const ticks = (uint64_t)t.QuadPart;
  uint64_t const hz    = (uint64_t)freq.QuadPart;
  return ticks / hz * 1000000000u + ticks % hz * 1000000000u / hz;
}

// printf writes UTF-8 bytes (the µ in "µs"), but the console decodes them with its own
// code page, 437 by default. The code page belongs to the console window, not to this
// process, so put the old one back on exit or the shell is left on UTF-8.
static UINT g_old_console_cp;

static void restore_console_cp(void)
{
  SetConsoleOutputCP(g_old_console_cp);
}

static void use_utf8_console(void)
{
  g_old_console_cp = GetConsoleOutputCP();
  // Both fail harmlessly (return 0) when there is no console, e.g. output to a pipe.
  if (g_old_console_cp != 0 && SetConsoleOutputCP(CP_UTF8))
    atexit(restore_console_cp);
}
#elif defined(__APPLE__)
#include <mach/mach_time.h>

static uint64_t now_ns(void)
{
  // macOS's CLOCK_MONOTONIC can be coarser than the hardware. mach_absolute_time reads the
  // hardware counter directly (24MHz, ~42ns per tick on Apple Silicon) in ticks, which
  // the timebase converts to ns. Split into quotient and remainder so the multiplication
  // by numer can't overflow.
  static mach_timebase_info_data_t tb;
  if (tb.denom == 0)
    mach_timebase_info(&tb);
  uint64_t const ticks = mach_absolute_time();
  return ticks / tb.denom * tb.numer + ticks % tb.denom * tb.numer / tb.denom;
}
#else
static uint64_t now_ns(void)
{
  // On x86 Linux this reads the CPU's timestamp counter, with ~ns resolution.
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return (uint64_t)t.tv_sec * 1000000000u + (uint64_t)t.tv_nsec;
}
#endif

/** Formats a duration like Rust's `{:.2?}`, e.g. "1.23ms". */
static char const *fmt_duration(char *buf, size_t size, uint64_t ns)
{
  if (ns < 1000)
    snprintf(buf, size, "%.2fns", (double)ns);
  else if (ns < 1000000)
    snprintf(buf, size, "%.2fµs", (double)ns / 1e3);
  else if (ns < 1000000000)
    snprintf(buf, size, "%.2fms", (double)ns / 1e6);
  else
    snprintf(buf, size, "%.2fs", (double)ns / 1e9);
  return buf;
}

/** Prints a duration right-aligned in 10 columns. */
static void print_duration(uint64_t ns)
{
  char buf[32];
  fmt_duration(buf, sizeof buf, ns);
  // The µ in "µs" takes two bytes but one column, so pad by display width by hand.
  int const pad = 10 - (int)strlen(buf) + (strstr(buf, "µ") ? 1 : 0);
  printf("%*s%s", pad, "", buf);
}

/** Prints a line of `len` hyphens. */
static void print_separator(int len)
{
  for (int i = 0; i < len; ++i)
    putchar('-');
  putchar('\n');
}

/** The length of the year at the start of a day's name, e.g. 4 for "2026_day_4". */
static size_t year_len(char const *name)
{
  return strcspn(name, "_");
}

/** Whether two days belong to the same year. */
static bool same_year(Day const *a, Day const *b)
{
  size_t const n = year_len(a->name);
  return n == year_len(b->name) && strncmp(a->name, b->name, n) == 0;
}

/** Prints the subtotal row for the year of `day`, between two separators. */
static void print_subtotal(Day const *day,
                           uint64_t   total_min,
                           uint64_t   total_median,
                           int        width,
                           int        separator_len)
{
  print_separator(separator_len);
  int const n = (int)year_len(day->name);
  printf("%.*s%-*s  ", n, day->name, width - n, " total");
  print_duration(total_min);
  printf("  ");
  print_duration(total_median);
  printf("\n");
  print_separator(separator_len);
}

static int cmp_u64(void const *a, void const *b)
{
  uint64_t const x = *(uint64_t const *)a, y = *(uint64_t const *)b;
  return (x > y) - (x < y);
}

/** Runs the selected benches, day by day, with a subtotal row after each year. */
static void run_selected_benches(char **filters, size_t n_filters, int width)
{
  printf("\n============== Benches ==============\n");
  /* A bench keeps running until it has used this much time (but always runs at least
   * once)... */
  uint64_t const BENCH_TIME_NS = 500000000;
  /* ...or has run this many times, whichever comes first. */
  size_t const BENCH_MAX_RUNS = 100;
  /* Each timed run calls the bench enough times in a row to take at least this long, and
   * records the average. The clock can be coarse (~42ns on Apple Silicon, ~100ns on
   * Windows), so a single short call would be rounded to whole ticks, and would also
   * include the cost of reading the clock. Benches that already take this
   * long are called once per run, as before. */
  uint64_t const BENCH_MIN_RUN_NS = 100000;
  printf("%-*s  %10s  %10s  %6s\n", width, "bench", "min", "median", "runs");
  // As wide as a row: the name, then the min, median and runs columns with their gaps.
  int const separator_len = width + 2 + 10 + 2 + 10 + 2 + 6;
  print_separator(separator_len);
  uint64_t *times = NULL;
  // A day of the year being totalled, and the sums of the min and median times of that
  // year's benches so far. NULL until the first selected bench.
  Day const *year_day  = NULL;
  uint64_t   total_min = 0, total_median = 0;
  for (size_t d = 0; d < ARRAY_LEN(DAYS); ++d) {
    Day const *day = DAYS[d];
    if (selected_width(filters, n_filters, day, day->benches, day->n_benches) < 0)
      continue;
    // Days are listed year by year, so a year ends where the next day's year differs.
    if (year_day != NULL && !same_year(year_day, day)) {
      print_subtotal(year_day, total_min, total_median, width, separator_len);
      total_min = total_median = 0;
    }
    year_day = day;
    if (day->setup)
      day->setup();
    for (size_t i = 0; i < day->n_benches; ++i) {
      Case const *c = &day->benches[i];
      if (!is_selected(filters, n_filters, day, c))
        continue;
      print_name(day, c, width);
      c->run();  // Warm-up.
      // Find how many calls a run needs: double until they take BENCH_MIN_RUN_NS.
      uint64_t calls = 1;
      for (;;) {
        uint64_t const t = now_ns();
        for (uint64_t k = 0; k < calls; ++k) c->run();
        if (now_ns() - t >= BENCH_MIN_RUN_NS)
          break;
        calls *= 2;
      }
      arr_clear(times);
      uint64_t const start = now_ns();
      while (arr_is_empty(times) ||
             (now_ns() - start < BENCH_TIME_NS && arr_len(times) < BENCH_MAX_RUNS)) {
        uint64_t const t = now_ns();
        for (uint64_t k = 0; k < calls; ++k) c->run();
        uint64_t const elapsed = (now_ns() - t) / calls;
        if (arr_push(times, elapsed) != OK) {
          fprintf(stderr, "error: out of memory\n");
          exit(1);
        }
      }
      qsort(times, arr_len(times), sizeof *times, cmp_u64);
      uint64_t const min = times[0], median = times[arr_len(times) / 2];
      print_duration(min);
      printf("  ");
      print_duration(median);
      printf("  %6zu\n", arr_len(times));
      total_min += min;
      total_median += median;
    }
    if (day->teardown)
      day->teardown();
  }
  if (year_day != NULL)
    print_subtotal(year_day, total_min, total_median, width, separator_len);
  arr_free(times);
  printf("\n");
}

int main(int argc, char **argv)
{
#ifdef _WIN32
  use_utf8_console();
#endif
  bool   tests = false, benches = false;
  char **filters   = argv + 1;  // Filters are compacted to the front of argv.
  size_t n_filters = 0;
  for (int i = 1; i < argc; ++i) {
    char *arg = argv[i];
    if (strcmp(arg, "--test") == 0) {
      tests = true;
    }
    else if (strcmp(arg, "--bench") == 0) {
      benches = true;
    }
    else if (strcmp(arg, "-h") == 0 || strcmp(arg, "--help") == 0) {
      printf("%s", USAGE);
      return 0;
    }
    else if (arg[0] == '-') {
      fprintf(stderr, "error: unknown option `%s`\n\n%s", arg, USAGE);
      return 2;
    }
    else {
      filters[n_filters++] = arg;
    }
  }
  if (!tests && !benches)
    tests = benches = true;

  // The widest selected name of each kind, or -1 if none of that kind are selected.
  int test_width = -1, bench_width = -1;
  for (size_t d = 0; d < ARRAY_LEN(DAYS); ++d) {
    Day const *day = DAYS[d];
    if (tests) {
      int const w = selected_width(filters, n_filters, day, day->tests, day->n_tests);
      test_width  = w > test_width ? w : test_width;
    }
    if (benches) {
      int const w = selected_width(filters, n_filters, day, day->benches, day->n_benches);
      bench_width = w > bench_width ? w : bench_width;
    }
  }
  if (test_width < 0 && bench_width < 0) {
    fprintf(stderr, "error: no tests or benches match the given filters\n");
    return 1;
  }
  int const width = test_width > bench_width ? test_width : bench_width;
  if (test_width >= 0)
    run_selected_tests(filters, n_filters, width);
  if (bench_width >= 0)
    run_selected_benches(filters, n_filters, width);
  return 0;
}
