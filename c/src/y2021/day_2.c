// clang-format off
/**
--- Day 2: Dive! ---

Now, you need to figure out how to pilot this thing.

It seems like the submarine can take a series of commands like forward 1, down 2, or up 3:

* forward X increases the horizontal position by X units.
* down X increases the depth by X units.
* up X decreases the depth by X units.

Note that since you're on a submarine, down and up affect your depth, and so they have the opposite result of what you might expect.

The submarine seems to already have a planned course (your puzzle input). You should probably figure out where it's going. For example:

forward 5
down 5
forward 8
up 3
down 8
forward 2

Your horizontal position and depth both start at 0. The steps above would then modify them as follows:

* forward 5 adds 5 to your horizontal position, a total of 5.
* down 5 adds 5 to your depth, resulting in a value of 5.
* forward 8 adds 8 to your horizontal position, a total of 13.
* up 3 decreases your depth by 3, resulting in a value of 2.
* down 8 adds 8 to your depth, resulting in a value of 10.
* forward 2 adds 2 to your horizontal position, a total of 15.

After following these instructions, you would have a horizontal position of 15 and a depth of 10. (Multiplying these together produces
150.)

Calculate the horizontal position and depth you would have after following the planned course. What do you get if you multiply your final
horizontal position by your final depth?
--- Day 2: Dive! ---

Now, you need to figure out how to pilot this thing.

It seems like the submarine can take a series of commands like forward 1, down 2, or up 3:

* forward X increases the horizontal position by X units.
* down X increases the depth by X units.
* up X decreases the depth by X units.

Note that since you're on a submarine, down and up affect your depth, and so they have the opposite result of what you might expect.

The submarine seems to already have a planned course (your puzzle input). You should probably figure out where it's going. For example:

forward 5
down 5
forward 8
up 3
down 8
forward 2

Your horizontal position and depth both start at 0. The steps above would then modify them as follows:

* forward 5 adds 5 to your horizontal position, a total of 5.
* down 5 adds 5 to your depth, resulting in a value of 5.
* forward 8 adds 8 to your horizontal position, a total of 13.
* up 3 decreases your depth by 3, resulting in a value of 2.
* down 8 adds 8 to your depth, resulting in a value of 10.
* forward 2 adds 2 to your horizontal position, a total of 15.

After following these instructions, you would have a horizontal position of 15 and a depth of 10. (Multiplying these together produces
150.)

Calculate the horizontal position and depth you would have after following the planned course. What do you get if you multiply your final
horizontal position by your final depth?

--- Part Two ---

Based on your calculations, the planned course doesn't seem to make any sense. You find the submarine manual and discover that the
process is actually slightly more complicated.

In addition to horizontal position and depth, you'll also need to track a third value, aim, which also starts at 0. The commands also mean
something entirely different than you first thought:

* down X increases your aim by X units.
* up X decreases your aim by X units.
* forward X does two things:

 * It increases your horizontal position by X units.
 * It increases your depth by your aim multiplied by X.

Again note that since you're on a submarine, down and up do the opposite of what you might expect: "down" means aiming in the positive
direction.

Now, the above example does something different:

* forward 5 adds 5 to your horizontal position, a total of 5. Because your aim is 0, your depth does not change.
* down 5 adds 5 to your aim, resulting in a value of 5.
* forward 8 adds 8 to your horizontal position, a total of 13. Because your aim is 5, your depth increases by 8*5=40.
* up 3 decreases your aim by 3, resulting in a value of 2.
* down 8 adds 8 to your aim, resulting in a value of 10.
* forward 2 adds 2 to your horizontal position, a total of 15. Because your aim is 10, your depth increases by 2*10=20 to a total of 60.

After following these new instructions, you would have a horizontal position of 15 and a depth of 60. (Multiplying these produces 900.)

Using this new interpretation of the commands, calculate the horizontal position and depth you would have after following the planned
course. What do you get if you multiply your final horizontal position by your final depth?
*/
// clang-format on

#include <case.h>
#include <util.h>

static inline char const *read_input_once(void)
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2021/day_2.txt");
  }
  return INPUT;
}

static inline uint32_t parse_integer(StrView line)
{
  uint32_t n = 0;
  for (char *c = line.start; c < line.end; ++c) {
    n = n * 10 + (uint32_t)(*c - '0');
  }
  return n;
}

static int32_t part_1(char const *input_str)
{
  StrView input = sv_trim(sv_from_str((char *)input_str));
  int32_t x = 0, y = 0;
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    if (sv_strip_prefix(&line, "forward ")) {
      x += parse_integer(line);
    }
    else if (sv_strip_prefix(&line, "up ")) {
      y -= parse_integer(line);
    }
    else if (sv_strip_prefix(&line, "down ")) {
      y += parse_integer(line);
    }
    else {
      REQUIRE_WITH_MSG(false, "Cannot parse line.");
    }
  }
  return x * y;
}

static int32_t part_2(char const *input_str)
{
  StrView input = sv_trim(sv_from_str((char *)input_str));
  int32_t x = 0, y = 0, aim = 0;
  while (!sv_is_empty(input)) {
    StrView line = sv_split_line(&input);
    if (sv_strip_prefix(&line, "forward ")) {
      uint32_t delta = parse_integer(line);
      x += delta;
      y += aim * delta;
    }
    else if (sv_strip_prefix(&line, "up ")) {
      aim -= parse_integer(line);
    }
    else if (sv_strip_prefix(&line, "down ")) {
      aim += parse_integer(line);
    }
    else {
      REQUIRE_WITH_MSG(false, "Cannot parse line.");
    }
  }
  return x * y;
}

static void t_part_1(void)
{
  REQUIRE(150 == part_1("forward 5\n"
                        "down 5\n"
                        "forward 8\n"
                        "up 3\n"
                        "down 8\n"
                        "forward 2\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(1714680 == part_1(input));
}

static void t_part_2(void)
{
  REQUIRE(900 == part_2("forward 5\n"
                        "down 5\n"
                        "forward 8\n"
                        "up 3\n"
                        "down 8\n"
                        "forward 2\n"));
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  REQUIRE(1963088820 == part_2(input));
}

static void b_part_1(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  int32_t answer = part_1(input);
  black_box(&answer);
}
static void b_part_2(void)
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  int32_t answer = part_2(input);
  black_box(&answer);
}

void register_2021_day_2(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2021_day_2_part_1", t_part_1})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2021_day_2_part_2", t_part_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2021_day_2_part_1", b_part_1})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2021_day_2_part_2", b_part_2})) == OK);
}
