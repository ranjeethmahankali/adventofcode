#include "harness.h"

#include <stdio.h>
#include <string.h>

int case_name_width(Case const *cases, size_t n)
{
  int width = 0;
  for (size_t i = 0; i < n; ++i) {
    int const len = (int)strlen(cases[i].name);
    if (len > width)
      width = len;
  }
  return width;
}

void print_case_name(Case const *c, int width)
{
  printf("%-*s  ", width, c->name);
  fflush(stdout);
}

void run_tests(Case const *cases, size_t n, int width)
{
  printf("\n=============== Tests ===============\n");
  for (size_t i = 0; i < n; ++i) {
    print_case_name(&cases[i], width);
    cases[i].run();
    printf("PASS\n");
  }
  printf("\n");
}
