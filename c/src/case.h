#pragma once

#include <stddef.h>

/**
 * A named test or bench. The name is shown to users and matched by filters, e.g.
 * "2026_day4_part_1".
 */
typedef struct
{
  char const *name;
  void (*run)(void);
} Case;

/**
 * Makes the compiler assume the memory at `p` is read, so benches can't have their work
 * optimized away. Call it on the result of the work being measured.
 */
static inline void black_box(void const *p)
{ __asm__ volatile("" : : "r"(p) : "memory"); }

/** The length of the longest name among the `n` cases, for aligning output. */
int case_name_width(Case const *cases, size_t n);

/**
 * Prints the case name padded to `width` and flushes, so that if the case aborts, the
 * error message appears right after the name of the case that caused it.
 */
void print_case_name(Case const *c, int width);

/**
 * Runs each of the `n` cases, printing its name and then PASS. A failing case aborts the
 * program.
 */
void run_tests(Case const *cases, size_t n, int width);
