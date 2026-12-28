// clang-format off
/**
--- Day 4: Security Through Obscurity ---

Finally, you come across an information kiosk with a list of rooms. Of course, the list is encrypted and full of decoy data, but the
instructions to decode the list are barely hidden nearby. Better remove the decoy data first.

Each room consists of an encrypted name (lowercase letters separated by dashes) followed by a dash, a sector ID, and a checksum in
square brackets.

A room is real (not a decoy) if the checksum is the five most common letters in the encrypted name, in order, with ties broken by
alphabetization. For example:

* aaaaa-bbb-z-y-x-123[abxyz] is a real room because the most common letters are a (5), b (3), and then a tie between x, y, and z, which
 are listed alphabetically.
* a-b-c-d-e-f-g-h-987[abcde] is a real room because although the letters are all tied (1 of each), the first five are listed alphabetically.
* not-a-real-room-404[oarel] is a real room.
* totally-real-room-200[decoy] is not.

Of the real rooms from the list above, the sum of their sector IDs is 1514.

What is the sum of the sector IDs of the real rooms?

--- Part Two ---

With all the decoy data out of the way, it's time to decrypt this list and get moving.

The room names are encrypted by a state-of-the-art shift cipher, which is nearly unbreakable without the right software. However, the
information kiosk designers at Easter Bunny HQ were not expecting to deal with a master cryptographer like yourself.

To decrypt a room name, rotate each letter forward through the alphabet a number of times equal to the room's sector ID. A becomes B, B
becomes C, Z becomes A, and so on. Dashes become spaces.

For example, the real name for qzmt-zixmtkozy-ivhz-343 is very encrypted name.

What is the sector ID of the room where North Pole objects are stored?
*/
// clang-format on

#include <harness.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static struct Result
{
  uint32_t part_1_total;
  uint32_t part_2_id;
} solve(char *input_str)
{
  StrView       input           = sv_trim(sv_from_str(input_str));
  struct Result result          = {0};
  uint8_t       all_counts[256] = {0};
  uint8_t      *counts          = all_counts + (ptrdiff_t)'a';
  while (!sv_is_empty(input)) {
    StrView line   = sv_split_line(&input);
    StrView chksum = {0};
    // Parsing exploits the fixed layout near the tail.
    chksum.start = line.end - 6;
    chksum.end   = line.end - 1;
    // We will keep the id string around, and only parse at the end, if the room is valid.
    StrView idstr = {.start = line.end - 10, .end = line.end - 7};
    line.end -= 11;         // Trim the id, the checksum, and the trailing hyphen.
    memset(counts, 0, 26);  // Now we count the occurrences.
    for (char *c = line.start; c < line.end; ++c) ++counts[*c - 'a'];
    bool valid = true;  // Check if this room is valid.
    for (uint32_t i = 0; i < 4; ++i) {
      uint32_t const j       = i + 1;
      char const     iletter = chksum.start[i];
      char const     jletter = chksum.start[j];
      uint8_t const  icount  = counts[iletter - 'a'];
      uint8_t const  jcount  = counts[jletter - 'a'];
      if (icount < jcount || (icount == jcount && iletter >= jletter)) {
        valid = false;
        break;
      }
    }
    if (!valid) continue;
    // Last letter of the checksum is the cutoff for the top-5. Go over the counts, and
    // ensure that any letter that is below the cutoff is not present in the chksum.
    char const    cutoff_letter  = chksum.start[4];
    uint8_t const cutoff_count   = counts[cutoff_letter - 'a'];
    uint32_t      n_above_cutoff = 0;
    for (uint32_t i = 0; i < 26; ++i) {
      char const letter = 'a' + (uint8_t)i;
      bool const is_above =
        counts[i] > cutoff_count || (counts[i] == cutoff_count && letter < cutoff_letter);
      n_above_cutoff += is_above;
    }
    if (n_above_cutoff != 4) continue;
    uint32_t id = 0;
    for (char *c = idstr.start; c < idstr.end; ++c) id = id * 10 + (*c - '0');
    result.part_1_total += id;
    // We're looking for the room 'northpole object storage' which needs to have a length
    // of 24, with hyphens at 9 and 16.
    if (sv_len(line) != 24 || line.start[9] != '-' || line.start[16] != '-') continue;
    // Now handle the part-2 decryption logic.
    char decrypted[10] = {0};
    decrypted[9]       = '\0';
    for (uint32_t i = 0; i < 9; ++i) {
      decrypted[i] = 'a' + (uint8_t)(((uint32_t)(line.start[i] - 'a') + id) % 26);
    }
    if (strcmp(decrypted, "northpole") == 0) { result.part_2_id = id; }
  }
  return result;
}

static char *INPUT = NULL;  // Read by setup, freed by teardown.

static void t_solve(void)
{
  REQUIRE(solve("aaaaa-bbb-z-y-x-123[abxyz]\n"
                "a-b-c-d-e-f-g-h-987[abcde]\n"
                "not-a-real-room-404[oarel]\n"
                "totally-real-room-200[decoy]\n")
            .part_1_total == 1514);
  struct Result result = solve(INPUT);
  REQUIRE(result.part_1_total == 278221);
  REQUIRE(result.part_2_id == 267);
}

static void b_solve(void)
{
  struct Result const result = solve(INPUT);
  black_box(&result);
}

static Case const TESTS[] = {
  {"solve", t_solve},
};

static Case const BENCHES[] = {
  {"solve", b_solve},
};

static void setup(void)
{
  // read_file_as_string returns a heap allocated arr; it is only const to callers.
  INPUT = read_file_as_string("inputs/2016/day_4.txt");
  REQUIRE_WITH_MSG(INPUT != NULL, "Cannot read inputs/2016/day_4.txt");
}

static void teardown(void)
{
  str_free(INPUT);
}

Day const DAY_2016_4 = {
  .name      = "2016_day_4",
  .setup     = setup,
  .teardown  = teardown,
  .tests     = TESTS,
  .n_tests   = ARRAY_LEN(TESTS),
  .benches   = BENCHES,
  .n_benches = ARRAY_LEN(BENCHES),
};
