// clang-format off
/**
--- Day 4: Perilous Pier ---

The ever-growing train slowly rolls to a stop near an array of shipping containers at the top secret North Pole port. Although these
containers surely hold many useful things, the Elves are specifically looking for a shipment of parabolas.

The shipping containers are normally well-organized, but things have fallen into mild disarray due to the recent weather. Even the
barcodes on the shipping containers have been too damaged to read clearly!

You'll need to repair the shipping container barcodes before you can track down the parabolas. You go to make a list of all of the existing
barcodes, but one of the Elves seems to have anticipated this situation and has already put together the list (your puzzle input) for you.

Each line of text in the list represents a single barcode. Barcodes consist of an ordered list of any of six colors: red (r), orange (o), yellow (y),
green (g), blue (b), and violet (v).

However, none of the barcodes are in good condition, and parts of the barcodes can't be read at all; whenever a color can't be determined,
a question mark (?) is given instead.

For example:

rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???

Because of the damage, all of the barcodes need to be reprinted. There is a barcode printer available, but it costs money to use due to a
licensing agreement nobody can quite remember.

Strangely, the barcode printer charges money per instruction and not based on the length of the barcode being printed. Each instruction
consists of a single color, and once you push "print", it will repeat that list of instructions until it has produced a barcode of the desired
length. (Once a barcode is printed, the printer's memory is cleared automatically, so you can't reuse instructions between barcodes.)

So, to produce the barcode rgbrgbrgbr, you could provide the printer with the instructions rgbrgbrgbr, but that would be more expensive
than necessary. Instead, you'll need to give it the shortest sequence of instructions possible. If you provide the printer with merely rgb, then
it will repeat that sequence until the correct length is reached, producing exactly the desired output of rgbrgbrgbr (the final gb or any
future rgbs are cut off automatically). So, the fewest instructions you could give the barcode printer to produce rgbrgbrgbr is 3.

The next barcode, ?rv, contains an illegible color. These colors probably weren't important anyway, so you can have the barcode printer
produce any color you like in those positions. So, while instructions like orv would cause the barcode to produce output matching the two
known colors in the correct positions, you can be more efficient; the instructions vr would cost only 2 and produce the barcode vrv
(cutting off the next rvrvrvr...), matching all of the known colors in the barcode you're trying to replace.

The barcode o??v???y requires a minimum of five instructions to reproduce, such as ovyvo. These instructions would cause the barcode
printer to produce ovyvoovy.

The barcode ??bg?v?? requires a minimum of four instructions; one way to do this is with bvbg, producing bvbgbvbg.

The barcode ??b????? requires a minimum of one instruction, b, which produces bbbbbbbb.

The fully-illegible barcode ??? can be replaced by sending the printer any instructions, so the minimum number of required instructions is
one (like, for example, r, which would produce rrr).

So, in this example, the total number of instructions required to produce every barcode is 16 (3 + 2 + 5 + 4 + 1 + 1).

Figure out the fewest number of instructions required to reprint each barcode in the list. What is the total number of required instructions?

--- Part Two ---

You give the Elves the barcode printer instructions, but there seems to have been a miscommunication. That document they gave you
wasn't a list of barcodes - it was one barcode. They aren't sure how all the random newlines got in there.

Start by removing all of the newlines in your document; this will leave you with the actual, very long barcode that needs reprinting. For
example, suppose you were originally given this document:

rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r

Removing the extra whitespace leaves you with this long barcode:

rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r

You still need to find the shortest sequence of instructions which causes the printer to eventually produce the barcode. In this example,
this requires a minimum of 16 instructions, such as rrovbrgogryybvro.

What is the fewest number of instructions required to reprint the single giant barcode?
 */
// clang-format on

#include <case.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <util.h>

static inline char const *read_input_once(void)
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2026/day_4.txt");
  }
  return INPUT;
}

static uint32_t find_cycle(StrView input, char **pattern_buf)
{
  char const illegal    = '?';
  char      *pattern    = *pattern_buf;
  uint32_t   cycle_size = (uint32_t)sv_len(input);  // Worst case.
  // Walk over the string, and see if the left part can be repeated to match the
  // remainder.
  for (char *mid = input.start + 1; mid < input.end; ++mid) {
    size_t const n_pattern = (size_t)(mid - input.start);
    arr_resize(pattern, n_pattern);
    memcpy(pattern, input.start, n_pattern);
    char const *pattern_end = pattern + n_pattern;
    char       *left        = pattern;
    char       *right       = mid;
    bool        found       = true;
    while (right < input.end) {
      if (*left == illegal) {
        *left = *right;
      }
      char l = *(left++), r = *(right++);
      if (l != r && r != illegal) {
        found = false;
        break;
      }
      if (left >= pattern_end) {  // The pattern cycles till we get to the end.
        left = pattern;
      }
    }
    if (found) {
      cycle_size = (uint32_t)n_pattern;
      break;
    }
  }
  *pattern_buf = pattern;
  return cycle_size;
}

static uint32_t part_1(char const *input_str)
{
  StrView  input       = sv_trim(sv_from_str((char *)input_str));
  uint32_t total       = 0;
  char    *pattern_buf = NULL;
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    total += find_cycle(line, &pattern_buf);
  }
  arr_free(pattern_buf);
  return total;
}

static uint32_t part_2(char const *input_str)
{
  StrView input = sv_trim(sv_from_str((char *)input_str));
  char   *code  = NULL;
  Status  ret   = arr_reserve(code, sv_len(input));
  REQUIRE(ret == OK);
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    ret          = str_push_sv(code, line);
    REQUIRE(ret == OK);
  }
  char    *pattern_buf = NULL;
  uint32_t output      = find_cycle(sv_from_str(code), &pattern_buf);
  arr_free(pattern_buf);
  str_free(code);
  return output;
}

static void t_part_1(void)
{
  REQUIRE(16 == part_1("rgbrgbrgbr\n"
                       "?rv\n"
                       "o??v???y\n"
                       "??bg?v??\n"
                       "??b?????\n"
                       "???\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(part_1(input) == 8076);
}

static void t_part_2(void)
{
  REQUIRE(16 == part_2("rro??\n"
                       "?g\n"
                       "?g???\n"
                       "??r?????\n"
                       "??g?\n"
                       "??\n"
                       "yy?v?o\n"
                       "???v\n"
                       "b?g??\n"
                       "?y??v?or\n"
                       "????r?o\n"
                       "??\n"
                       "?????\n"
                       "?r??v?r\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(part_2(input) == 1520);
}

static void b_part_1(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t answer = part_1(input);
  black_box(&answer);
}

static void b_part_2(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t answer = part_2(input);
  black_box(&answer);
}

void register_2026_day_4(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_4_part_1", t_part_1})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_4_part_1", b_part_1})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_4_part_2", t_part_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_4_part_2", b_part_2})) == OK);
}
