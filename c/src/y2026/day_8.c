// clang-format off
/**
--- Day 8: Word Pass ---

This mountain pass is the only entrance to a large underground neutrino collector, and so the Elves made sure to put a dedicated train
station here for easy neutrino transportation.

To access the facility, you need to know a special word which acts as the password for the pass. The pass password word used to be too
easy to guess, so now the Elves instead generate it anticryptographically from a seed and some parameters (your puzzle input). Once
generated, you can pass the pass password word challenge by passing the pass password word to the pass facility warden.

The seed is a small string of letters that act as the starting point for the string extension algorithm. The algorithm lets you generate a
much longer string of letters from the seed. The parameters tell you which letters in the much longer string are the actual password.

The algorithm extends the seed into a much longer string over a series of steps. Each step takes the string from the previous step as input
and produces a new, longer string. (On step 1, there is no previous step, and so its input is the seed.)

On each step N (starting with N=1), find the N letters that start from the Nth letter in the string, and copy those letters in the reverse order
to the end of the string. So, step 1 would use just the first letter of the string, step 2 would use the 2 letters starting with the 2nd letter in
the string, step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.

For example, suppose you had the following situation:

Seed: abcde
Password start: 60
Password length: 8

First, use the algorithm to extend the seed until it is long enough to contain the password. In this diagram, ^ points at the letters that are
about to be copied, and v points at where those letters ended up (in reverse order) after that step completed:

Step 1:
abcde
^    v
abcdea

Step 2:
abcdea
 ^^   vv
abcdeacb

Step 3:
abcdeacb
  ^^^   vvv
abcdeacbedc

Step 4:
abcdeacbedc
   ^^^^    vvvv
abcdeacbedccaed

Step 5:
abcdeacbedccaed
    ^^^^^      vvvvv
abcdeacbedccaedebcae

Step 6:
abcdeacbedccaedebcae
     ^^^^^^         vvvvvv
abcdeacbedccaedebcaecdebca

Step 7:
abcdeacbedccaedebcaecdebca
      ^^^^^^^             vvvvvvv
abcdeacbedccaedebcaecdebcaaccdebc

Step 8:
abcdeacbedccaedebcaecdebcaaccdebc
       ^^^^^^^^                  vvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb

Step 9:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
        ^^^^^^^^^                        vvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde

Step 10:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
         ^^^^^^^^^^                               vvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd

Step 11:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
          ^^^^^^^^^^^                                       vvvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc

Once the string is long enough to contain the password, it can be read from the string based on the "Password start" and "Password
length" parameters:

Password starting at 60th letter, 8 letters long:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
                                                           ^^^^^^^^

So, in this example, the password is dceacbed.

Using the seed, password start, and password length given to you by the Elves, what is the password?

--- Part Two ---

The pass facility warden says the pass password word does not pass. The Elves look worried for a moment, but then realize they forgot to
tell you about a recent change to the security protocol:

You need to add 100000000000000 to the "Password start" value.

So, using the same example as before:

Seed: abcde
Password start: 60
Password length: 8

The actual password start value you would need to use in this example is 100000000000060. After running the string extension algorithm a
bit longer, you can find the correct password in the extended string by looking at the 8 letters starting with the 100000000000060th letter:
edebcaac.

Add 100000000000000 to your password start. What is the new password?
*/
// clang-format on

#include <case.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static inline char const *read_input_once(void)
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2026/day_8.txt");
  }
  return INPUT;
}

static inline uint64_t parse_integer(StrView s)
{
  uint64_t out = 0;
  for (char *c = s.start; c < s.end; ++c) {
    out = out * 10 + (uint64_t)(*c - '0');
  }
  return out;
}

static inline uint64_t isqrt(uint64_t n)
{
  if (n < 2) {
    return n;
  }
  uint64_t low  = 1;
  uint64_t high = n / 2;
  uint64_t ans  = 1;
  while (low <= high) {
    uint64_t mid = low + (high - low) / 2;
    if (mid <= n / mid) {  // Check mid * mid <= n without overflowing
      ans = mid;
      low = mid + 1;
    }
    else {
      high = mid - 1;
    }
  }
  return ans;
}

static char *solve(char const *input_str, uint64_t password_start)
{
  // Parse input.
  StrView input = sv_trim(sv_from_str((char *)input_str));
  sv_split_at_delim(&input, ':');
  StrView seed = sv_trim_left(sv_split_line(&input));
  sv_split_at_delim(&input, ':');
  uint64_t start = parse_integer(sv_trim_left(sv_split_line(&input))) + password_start;
  sv_split_at_delim(&input, ':');
  uint64_t pass_len = parse_integer(sv_trim_left(sv_split_line(&input)));
  size_t   seed_len = sv_len(seed);
  // Run the fancy algo.
  char *out = NULL;
  for (uint64_t j = start; j < start + pass_len; ++j) {
    uint64_t i = j;
    while (i > seed_len) {
      uint64_t sqr   = 1 + 8 * (i - seed_len);
      uint64_t sqrt  = isqrt(sqr);
      uint64_t run   = ((sqrt - 1) / 2) + ((sqrt * sqrt == sqr) ? 0 : 1);
      uint64_t upper = (run * run + run) / 2;
      i              = run + upper + seed_len - i;
    }
    Status ret = str_push(out, seed.start[--i]);
    REQUIRE(ret == OK);
  }
  return out;
}

static void t_part_1(void)
{
  char *pass = solve(
    "Seed: abcde\n"
    "Password start: 60\n"
    "Password length: 8\n",
    0);
  REQUIRE(0 == strcmp(pass, "dceacbed"));
  str_free(pass);
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  pass = solve(input, 0);
  REQUIRE(0 == strcmp(pass, "qrchgnvjnqjhgnqr"));
  str_free(pass);
}

static void t_part_2(void)
{
  char *pass = solve(
    "Seed: abcde\n"
    "Password start: 60\n"
    "Password length: 8\n",
    100000000000000);
  REQUIRE(0 == strcmp(pass, "edebcaac"));
  str_free(pass);
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  pass = solve(input, 100000000000000);
  REQUIRE(0 == strcmp(pass, "hgqnvjrchhjqrchg"));
  str_free(pass);
}

static void b_part_1(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  char *pass = solve(input, 0);
  black_box(pass);
  str_free(pass);
}

static void b_part_2(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  char *pass = solve(input, 100000000000000);
  black_box(pass);
  str_free(pass);
}

void register_2026_day_8(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_8_part_1", t_part_1})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_8_part_1", b_part_1})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_8_part_2", t_part_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_8_part_2", b_part_2})) == OK);
}
