// Fake day: counts words, to exercise the harness. Not a puzzle.

#include <stdio.h>

#include "case.h"
#include "container.h"
#include "macros.h"

static char INPUT[] = "the quick brown fox\njumps over\nthe lazy dog\n";

static size_t count_words(char *text)
{
  size_t  n    = 0;
  StrView rest = sv_from_str(text);
  while (!sv_is_empty(rest)) {
    StrView line = sv_split_line(&rest);
    while (!sv_is_empty(line)) {
      StrView word = sv_trim(sv_split_at_delim(&line, ' '));
      if (!sv_is_empty(word))
        ++n;
    }
  }
  return n;
}

static void t_count_words(void)
{
  char empty[] = "";
  REQUIRE(count_words(empty) == 0);
  REQUIRE(count_words(INPUT) == 9);
}

static void b_count_words(void)
{
  size_t const n = count_words(INPUT);
  black_box(&n);
}

void register_0000_day_2(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"0000_day2_count_words", t_count_words})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"0000_day2_count_words", b_count_words})) == OK);
}
