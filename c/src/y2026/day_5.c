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
#include <stdio.h>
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
  union
  {
    uint32_t value;
    struct
    {
      uint8_t first;
      uint8_t second;
    };
  };
  enum
  {
    APPEND,
    MUL,
    DIV,
    REPLACE,
    OCT,
    BKSP
  } tag;
} Button;

static uint8_t *to_digits(uint32_t value, uint8_t base)
{
  static _Thread_local uint8_t *buf = NULL;
  arr_clear(buf);
  while (value) {
    uint8_t d = value % base;
    arr_push(buf, d);
    value /= (uint32_t)base;
  }
  return buf;
}

static uint32_t from_digits(uint8_t *digits, size_t n_digits, uint8_t base)
{
  uint32_t multiplier = 1;
  uint32_t total      = 0;
  uint8_t *end        = digits + n_digits;
  for (uint8_t *d = digits; d < end; ++d) {
    total += (*d) * multiplier;
    multiplier *= base;
  }
  return total;
}

static uint32_t press_button(uint32_t value, Button btn)
{
  switch (btn.tag) {
  case APPEND:
    return value * 10 + (uint32_t)btn.value;
  case MUL:
    return value * (uint32_t)btn.value;
  case DIV:
    return value / (uint32_t)btn.value;
  case REPLACE: {
    if (value == 0 && btn.first == 0) {
      return (uint32_t)btn.second;
    }
    uint8_t *digits = to_digits(value, 10);
    for (uint8_t *d = digits; d < arr_end(digits); ++d) {
      if (*d == btn.first) {
        *d = btn.second;
      }
    }
    return from_digits(digits, arr_len(digits), 10);
  }
  case OCT: {
    uint8_t *digits = to_digits(value, 8);
    return from_digits(digits, arr_len(digits), 10);
  }
  case BKSP: {
    if (value == 0) {
      return 0;
    }
    uint8_t *digits   = to_digits(value, 10);
    size_t   n_digits = arr_len(digits);
    if (n_digits) {
      --n_digits;
    }
    return from_digits(digits + 1, n_digits, 10);
  }
  }
}

static void t_edge_cases()
{
  static struct
  {
    Button   button;
    uint32_t initial;
    uint32_t final;
  } cases[] = {
    {.button = (Button) {.tag = APPEND, .value = 3}, .initial = 0, .final = 3},
    {.button = (Button) {.tag = APPEND, .value = 3}, .initial = 3, .final = 33},
    {.button = (Button) {.tag = MUL, .value = 11}, .initial = 0, .final = 0},
    {.button = (Button) {.tag = MUL, .value = 11}, .initial = 123, .final = 1353},
    {.button = (Button) {.tag = DIV, .value = 7}, .initial = 118, .final = 16},
    {.button = (Button) {.tag = DIV, .value = 7}, .initial = 16, .final = 2},
    {.button  = (Button) {.tag = REPLACE, .first = 1, .second = 8},
     .initial = 101,
     .final   = 808},
    {.button  = (Button) {.tag = REPLACE, .first = 0, .second = 8},
     .initial = 0,
     .final   = 8},
    {.button = (Button) {.tag = OCT}, .initial = 123, .final = 173},
    {.button = (Button) {.tag = OCT}, .initial = 173, .final = 255},
    {.button = (Button) {.tag = BKSP}, .initial = 26, .final = 2},
    {.button = (Button) {.tag = BKSP}, .initial = 2, .final = 0},
  };
  static size_t n_cases = sizeof(cases) / sizeof(cases[0]);
  for (size_t i = 0; i < n_cases; ++i) {
    REQUIRE(cases[i].final == press_button(cases[i].initial, cases[i].button));
  }
}

static uint32_t parse_integer(StrView s)
{
  uint32_t total = 0;
  uint32_t base  = 1;
  for (char *c = s.start; c < s.end; ++c) {
    total += (*c - '0') * base;
    base *= 10;
  }
  return total;
}

static void solve(char const *input_str, uint32_t *result_1, uint32_t *result_2)
{
  Button *buttons = NULL;
  {
    StrView input = sv_trim(sv_from_str((char *)input_str));
    while (!sv_is_empty(input)) {
      StrView word = sv_split_at_delim(&input, ' ');
      REQUIRE(sv_len(word) > 2);
      // Remove brackets.
      word.start++;
      word.end--;
      Button btn = {0};
      if (sv_eq(word, sv_from_str("oct"))) {
        btn.tag = OCT;
      }
      else if (sv_eq(word, sv_from_str("bksp"))) {
        btn.tag = BKSP;
      }
      else if (*word.start == '*') {
        btn.tag = MUL;
        REQUIRE(sv_len(word) > 1);
        word.start++;
        btn.value = parse_integer(word);
      }
      else if (*word.start == '/') {
        btn.tag = DIV;
        REQUIRE(sv_len(word) > 1);
        word.start++;
        btn.value = parse_integer(word);
      }
      else if (sv_contains_str(word, "->")) {
        StrView first = sv_split_at_delim(&word, '-');
        REQUIRE(sv_len(word) > 1);
        word.start++;
        btn.tag    = REPLACE;
        btn.first  = (uint8_t)parse_integer(first);
        btn.second = (uint8_t)parse_integer(word);
      }
      else {
        btn.tag   = APPEND;
        btn.value = parse_integer(word);
      }
      arr_push(buttons, btn);
    }
  }
  uint32_t *numset = NULL;
  {
    typedef struct
    {
      uint32_t value;
      uint8_t  depth;
    } Item;
    Item *queue = NULL;
    {
      Item first = {.value = 0, .depth = 0};
      que_push(queue, first);
    }
    while (!que_is_empty(queue)) {
      Item item = {0};
      que_pop(queue, &item);
      if (hset_put(numset, item.value) && item.depth < 3) {
        for (size_t i = 0; i < arr_len(buttons); ++i) {
          Item next = {.value = press_button(item.value, buttons[i]),
                       .depth = item.depth + 1};
          que_push(queue, next);
        }
      }
    }
    que_free(queue);
    *result_1    = 0;
    size_t count = hset_len(numset);
    for (size_t i = 0; i < count; ++i) {
      *result_1 += numset[i];
    }
  }
  {
    hset_clear(numset);
    uint32_t *queue = NULL;
    que_push(queue, 0);
    while (!que_is_empty(queue)) {
      uint32_t value = 0;
      que_pop(queue, &value);
      if (hset_put(numset, value)) {
        for (size_t i = 0; i < arr_len(buttons); ++i) {
          uint32_t next = press_button(value, buttons[i]);
          if (next < 10000) {
            que_push(queue, next);
          }
        }
      }
    }
    *result_2    = 0;
    size_t count = hset_len(numset);
    for (size_t i = 0; i < count; ++i) {
      *result_2 += numset[i];
    }
  }
  hset_free(numset);
  arr_free(buttons);
}

static void t_part_1_and_2()
{
  uint32_t result_1 = 0, result_2 = 0;
  solve("[9] [*9] [/2] [1->9] [oct] [bksp]", &result_1, &result_2);
  REQUIRE(4268 == result_1);
  REQUIRE(35332647 == result_2);
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  solve(input, &result_1, &result_2);
  REQUIRE(19953 == result_1);
  REQUIRE(39567867 == result_2);
}

static void b_part_1_and_2()
{
  char const *input = read_input_once();
  REQUIRE(input != NULL);
  uint32_t result_1 = 0, result_2 = 0;
  solve(input, &result_1, &result_2);
  black_box(&result_1);
  black_box(&result_2);
}

void register_2026_day_5(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_5_edge_cases", t_edge_cases})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_5_part_1_and_2", t_part_1_and_2})) == OK);
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_5_part_1_and_2", b_part_1_and_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_5_part_1_and_2", b_part_1_and_2})) == OK);
}
