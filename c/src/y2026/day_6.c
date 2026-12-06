// clang-format off
/**
--- Day 5: Rhythmic Factory ---

You exit the mountain pass and turn the corner to arrive at some kind of large manufacturing facility. Although the facility produces a vast
assortment of useful components, what you're here for today is multiple large tanks of magic smoke.

The Elves don't need any help loading the magic smoke onto the train, so you spend a few minutes exploring the interesting machines in
the facility. In one room, a group of Elves is struggling to operate what appears to be a normal microwave.

As you approach, you discover that the Elves are just trying to figure out how to input the appropriate cook time for their lunch. Once
you're close enough to read the button labels, you immediately realize the problem: this isn't actually a normal microwave at all. It's a
fancy microwave.

Fancy microwaves are similar to normal microwaves. They have a screen which can display digits, and they have buttons that let you input
the cook time. However, one important difference is that fancy microwaves have unusual buttons (for optimized product experience
ergonomics, apparently).

The screen initially displays the value 0. The available buttons (your puzzle input) might be any of the following, where A and B are
placeholders for numbers:

* [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen
 currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
* [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0;
 if the screen currently shows 123, pushing [*11] would change the value to 1353.
* [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the
 value to 16; pushing [/7] again would change the value to 2.
* [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would
 change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
* [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing
 [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
* [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes
 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change
 the value to 0, and pushing [bksp] again would leave the value as 0.

Rather than call you every time they want to cook something in the microwave, the Elves would like to know every number that they can
reach with at most three button presses (starting from the screen displaying 0).

For example, suppose the fancy microwave had these buttons:

[9] [*9] [/2] [1->9] [oct] [bksp]

Starting from 0, you could obtain the following numbers with at most three button presses (where each number is followed by an example
method to obtain it):

0: (no buttons pushed)
1: [9][oct][bksp]
2: [9][/2][/2]
4: [9][/2]
5: [9][oct][/2]
8: [9][*9][bksp]
9: [9]
11: [9][oct]
13: [9][oct][oct]
36: [9][/2][*9]
40: [9][*9][/2]
49: [9][9][/2]
81: [9][*9]
89: [9][*9][1->9]
99: [9][9]
119: [9][oct][9]
121: [9][*9][oct]
143: [9][9][oct]
729: [9][*9][*9]
819: [9][*9][9]
891: [9][9][*9]
999: [9][9][9]

The sum of all of these numbers (counting each distinct number only once) is 4268.

Considering just the buttons on the Elves' fancy microwave, what is the sum of every number reachable in at most three button presses?

--- Part Two ---

Sometimes, when their code is compiling, the Elves have time for more than three button presses. They'd like to know every number they
can make using the buttons on the fancy microwave.

Of course, even fancy microwaves have limits, regardless of what the fancy salespeople want you to believe. In this case, the fancy
microwave's screen can only display at most four digits. As a safety feature, if a button would cause the value displayed by the screen to
exceed four digits, that button instead does nothing.

So, if the displayed value were 4096, pushing [*2] would change the value to 8192. However, pushing [*2] while the screen shows 8192
would have no effect, leaving the displayed value as 8192.

Consider the above example again. Starting from 0, you could obtain many different numbers with any number of button presses. The sum
of every distinct number you could obtain is 35332647.

What is the sum of every number reachable in any number of button presses?
 */
// clang-format on

#include <case.h>
#include <stdint.h>
#include <util.h>

static inline char const *read_input_once()
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2026/day_5.txt");
  }
  return INPUT;
}

typedef struct
{
  uint32_t id;
  int32_t  x;
  int32_t  y;
} Placement;

static void solve(
  char const *input_str,
  // Just learned now: The compiler will enforce at an array of at least 3
  // values with this static keyword. Not fool proof, but better than nothing.
  Placement placements[static 3],
  uint32_t  query,
  uint32_t *out_middle_most,
  int32_t   out_query_coords[static 2])
{
  REQUIRE(false);
}

static void t_part_1_and_2()
{
  int32_t  query_pos[2] = {0};
  uint32_t middle_light = UINT32_MAX;
  // Example.
  solve(
    "7-8\n"
    "6-9,8\n"
    "1-4,6\n"
    "5-7,6,2\n"
    "9-2,4\n"
    "3-1\n"
    "8-3\n",
    (Placement[3]) {(Placement) {.id = 1, .x = 11, .y = 20},
                    (Placement) {.id = 2, .x = 10, .y = 22},
                    (Placement) {.id = 3, .x = 12, .y = 20}},
    7,
    &middle_light,
    query_pos);
  REQUIRE(middle_light == 6);
  REQUIRE(query_pos[0] == 12 && query_pos[1] == 22);
  // Input.
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  solve(input,
        (Placement[3]) {(Placement) {.id = 1, .x = 47, .y = 30},
                        (Placement) {.id = 2, .x = 29, .y = 59},
                        (Placement) {.id = 3, .x = 56, .y = 35}},
        2026,
        &middle_light,
        query_pos);
  REQUIRE(middle_light == 625);
  REQUIRE(query_pos[0] == 43 && query_pos[1] == 37);
}

static void b_part_1_and_2()
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  int32_t  query_pos[2] = {0};
  uint32_t middle_light = UINT32_MAX;
  solve(input,
        (Placement[3]) {(Placement) {.id = 1, .x = 47, .y = 30},
                        (Placement) {.id = 2, .x = 29, .y = 59},
                        (Placement) {.id = 3, .x = 56, .y = 35}},
        2026,
        &middle_light,
        query_pos);
  black_box(&middle_light);
  black_box(query_pos);
}

void register_2026_day_5(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_5_part_1_and_2", t_part_1_and_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_5_part_1_and_2", b_part_1_and_2})) == OK);
}
