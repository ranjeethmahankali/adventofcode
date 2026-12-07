#define _POSIX_C_SOURCE 200809L  // For clock_gettime.

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "case.h"
#include "util.h"

void register_2021(Case **tests, Case **benches);
void register_2026(Case **tests, Case **benches);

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

/** Whether the name contains any of the filters. No filters select everything. */
static bool is_selected(char **filters, size_t n_filters, char const *name)
{
  if (n_filters == 0)
    return true;
  for (size_t i = 0; i < n_filters; ++i) {
    if (strstr(name, filters[i]) != NULL)
      return true;
  }
  return false;
}

/** The selected cases from `all`, in registration order. */
static Case *select_cases(Case *all, char **filters, size_t n_filters)
{
  Case *out = NULL;
  for (size_t i = 0; i < arr_len(all); ++i) {
    if (is_selected(filters, n_filters, all[i].name) && arr_push(out, all[i]) != OK) {
      fprintf(stderr, "error: out of memory\n");
      exit(1);
    }
  }
  return out;
}

#ifdef _WIN32
#  define WIN32_LEAN_AND_MEAN
#  include <windows.h>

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
{ SetConsoleOutputCP(g_old_console_cp); }

static void use_utf8_console(void)
{
  g_old_console_cp = GetConsoleOutputCP();
  // Both fail harmlessly (return 0) when there is no console, e.g. output to a pipe.
  if (g_old_console_cp != 0 && SetConsoleOutputCP(CP_UTF8))
    atexit(restore_console_cp);
}
#else
static uint64_t now_ns(void)
{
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

static int cmp_u64(void const *a, void const *b)
{
  uint64_t const x = *(uint64_t const *)a, y = *(uint64_t const *)b;
  return (x > y) - (x < y);
}

static void run_benches(Case *cases, int width)
{
  printf("\n============== Benches ==============\n");
  /* A bench keeps running until it has used this much time (but always runs at least
   * once)... */
  uint64_t const BENCH_TIME_NS = 500000000;
  /* ...or has run this many times, whichever comes first. */
  size_t const BENCH_MAX_RUNS = 100;
  printf("%-*s  %10s  %10s  %6s\n", width, "bench", "min", "median", "runs");
  uint64_t *times = NULL;
  for (size_t i = 0; i < arr_len(cases); ++i) {
    print_case_name(&cases[i], width);
    cases[i].run();  // Warm-up.
    arr_clear(times);
    uint64_t const start = now_ns();
    while (arr_is_empty(times) ||
           (now_ns() - start < BENCH_TIME_NS && arr_len(times) < BENCH_MAX_RUNS)) {
      uint64_t const t = now_ns();
      cases[i].run();
      uint64_t const elapsed = now_ns() - t;
      if (arr_push(times, elapsed) != OK) {
        fprintf(stderr, "error: out of memory\n");
        exit(1);
      }
    }
    qsort(times, arr_len(times), sizeof *times, cmp_u64);
    char min[32], median[32];
    // The µ in "µs" takes two bytes but one column, so pad by display width by hand.
    fmt_duration(min, sizeof min, times[0]);
    fmt_duration(median, sizeof median, times[arr_len(times) / 2]);
    int const min_pad    = 10 - (int)strlen(min) + (strstr(min, "µ") ? 1 : 0);
    int const median_pad = 10 - (int)strlen(median) + (strstr(median, "µ") ? 1 : 0);
    printf(
      "%*s%s  %*s%s  %6zu\n", min_pad, "", min, median_pad, "", median, arr_len(times));
  }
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

  Case *all_tests = NULL, *all_benches = NULL;
  register_2021(&all_tests, &all_benches);
  register_2026(&all_tests, &all_benches);

  Case *selected_tests   = tests ? select_cases(all_tests, filters, n_filters) : NULL;
  Case *selected_benches = benches ? select_cases(all_benches, filters, n_filters) : NULL;
  if (arr_is_empty(selected_tests) && arr_is_empty(selected_benches)) {
    fprintf(stderr, "error: no tests or benches match the given filters\n");
    return 1;
  }
  int const test_width  = case_name_width(selected_tests, arr_len(selected_tests));
  int const bench_width = case_name_width(selected_benches, arr_len(selected_benches));
  int const width       = test_width > bench_width ? test_width : bench_width;
  if (!arr_is_empty(selected_tests))
    run_tests(selected_tests, arr_len(selected_tests), width);
  if (!arr_is_empty(selected_benches))
    run_benches(selected_benches, width);

  arr_free(all_tests);
  arr_free(all_benches);
  arr_free(selected_tests);
  arr_free(selected_benches);
  return 0;
}
