// clang-format off
/**
--- Day 6: Obscured Airfield ---

Visibility from the storms is so bad that you don't even notice the towering control tower until you're almost right next to it. Although
there haven't been any planes in or out recently, an entire delivery of pixie dust is still here from one of the last planes that made it in.
Since it's not a very safe substance to handle, the Elves shoo you away while they transfer it to the train.

Because no planes are flying, the airfield staff are taking this opportunity to install a completely new airfield lighting system. The lighting
system is a large, square grid of lights; each light is connected to the orthogonally (not diagonally) adjacent lights by wires.

There's just one problem: the lighting system is currently all tangled up, and the Elves are having trouble untangling it. Fortunately, it
comes with an instruction manual (your puzzle input) which describes which lights are connected to which other lights.

For example, suppose you had the following instruction manual:

7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3

Each line of text contains the ID of a light, a dash, and then a comma-separated list of other light IDs that the first light is connected to.
So, the line 7-8 means "light 7 is connected to light 8", while the line 5-7,6,2 means "light 5 is connected to light 7, light 6, and light 2"
(but says nothing about whether lights 7, 6, or 2 are connected with each other). Connections aren't directional; 1-2 means the same thing
as 2-1.

Visually, the above example unfolds into the following shape:

4--9--2
|  |  |
1--6--5
|  |  |
3--8--7

To begin, the Elves would like to know the ID of the light which is exactly in the middle of the grid. In the above example, the ID of the light
in the middle of the grid is 6.

Analyze the wire connections described in the instruction manual. What is the ID of the light which is exactly in the middle of the grid?

--- Part Two ---

Based on your analysis, the Elves start to untangle the giant grid of lights and wires. Directly connected lights are all the same distance
apart, and the wires neatly form squares with lights at the corners. However, they quickly realize a new problem: they don't know the
correct orientation for the grid!

Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting
the lights with IDs 1, 2, and 3 at specific coordinates:

* The light with ID 1 goes at coordinates 47,30.
* The light with ID 2 goes at coordinates 29,59.
* The light with ID 3 goes at coordinates 56,35.

After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly
oriented.

In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID
3 at 12,20, then the light with ID 7 would end up at coordinates 12,22. (This example uses much smaller coordinates for light IDs 1, 2, and
3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list
above.)

Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?

--- Part Two ---

Based on your analysis, the Elves start to untangle the giant grid of lights and wires. Directly connected lights are all the same distance
apart, and the wires neatly form squares with lights at the corners. However, they quickly realize a new problem: they don't know the
correct orientation for the grid!

Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting
the lights with IDs 1, 2, and 3 at specific coordinates:

* The light with ID 1 goes at coordinates 47,30.
* The light with ID 2 goes at coordinates 29,59.
* The light with ID 3 goes at coordinates 56,35.

After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly
oriented.

In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID
3 at 12,20, then the light with ID 7 would end up at coordinates 12,22. (This example uses much smaller coordinates for light IDs 1, 2, and
3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list
above.)

Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?
 */
// clang-format on

#include <case.h>
#include <stdint.h>
#include <string.h>
#include <util.h>

static inline char const *read_input_once()
{
  static char const *INPUT = NULL;
  if (INPUT == NULL) {
    INPUT = read_file_as_string("inputs/2026/day_6.txt");
  }
  return INPUT;
}

typedef struct
{
  uint32_t id;
  int32_t  x;
  int32_t  y;
} Placement;

typedef struct
{
  uint32_t links[4];
  uint32_t count;
} Link;

static Link *link_nodes(Link *links, uint32_t left, uint32_t right)
{
  uint32_t n = left;
  if (n < right) {
    n = right;
  }
  if (++n > arr_len(links)) {
    arr_resize(links, n);
  }
  links[left].links[links[left].count++]   = right;
  links[right].links[links[right].count++] = left;
  return links;
}

static int32_t sweep_coord(Link *links,
                           int32_t (*pos)[2],
                           uint32_t const corner,
                           uint8_t const  coord,
                           void         **visited_buf,
                           void         **queue_buf)
{
  size_t const n_nodes = arr_len(links);
  REQUIRE(arr_len(pos) == n_nodes);
  typedef struct
  {
    uint32_t id;
    int32_t  coord;
  } Item;
  Item *queue = *queue_buf;
  {
    que_clear(queue);
    Item first = {.id = corner, .coord = 0};
    que_push(queue, first);
  }
  bool *visited = *visited_buf;
  {
    arr_resize(visited, n_nodes);
    memset(visited, 0, n_nodes * sizeof(*visited));
    visited[corner] = true;
  }
  // Collect the chain of nodes along the edge.
  for (uint32_t next = links[corner].links[coord];;) {
    Item item = {.id = next, .coord = 0};
    que_push(queue, item);
    visited[next]           = true;
    uint32_t const nb_count = links[next].count;
    if (nb_count == 2) {
      break;  // We reached the other corner.
    }
    bool found = false;
    for (uint32_t i = 0; i < nb_count; ++i) {
      uint32_t nb = links[next].links[i];
      if (links[nb].count < 4 && !visited[nb]) {
        next  = nb;
        found = true;
        break;
      }
    }
    REQUIRE(found);
  }
  // Sweep the grid and assign coordinates.
  int32_t max_coord = 0;
  while (!que_is_empty(queue)) {
    Item item = {0};
    que_pop(queue, &item);
    pos[item.id][coord] = item.coord;
    if (item.coord > max_coord) {
      max_coord = item.coord;
    }
    uint32_t const nb_count = links[item.id].count;
    for (uint32_t i = 0; i < nb_count; ++i) {
      uint32_t const next = links[item.id].links[i];
      if (!visited[next]) {
        Item next_item = {.id = next, .coord = item.coord + 1};
        que_push(queue, next_item);
        visited[next] = true;
        break;
      }
    }
  }
  *visited_buf = visited;
  *queue_buf   = queue;
  return max_coord;
}

static void solve(
  char const *input_str,
  // Just learned now: The compiler will enforce at an array of at least 3
  // values with this static keyword. Not fool proof, but better than nothing.
  Placement placements[static 3],
  uint32_t  query,
  uint32_t *out_middle_light,
  int32_t   out_query_coords[static 2])
{
  // Parse the graph from the string.
  Link *links = NULL;
  {
    StrView input = sv_trim(sv_from_str((char *)input_str));
    enum
    {
      LEFT,
      RIGHT
    } state        = LEFT;
    uint32_t left  = 0;
    uint32_t right = 0;
    for (char *c = input.start; c < input.end; ++c) {
      switch (*c) {
      case '-':
        REQUIRE(state == LEFT && right == 0);
        state = RIGHT;
        break;
      case ',': {  // Create link between the left and the right.
        REQUIRE(state == RIGHT);
        links = link_nodes(links, left, right);
        right = 0;
        break;
      }
      case '\n':
        REQUIRE(state == RIGHT);
        links = link_nodes(links, left, right);
        left  = 0;
        right = 0;
        state = LEFT;
        break;
      default: {  // We found a digit.
        switch (state) {
        case LEFT:
          left = left * 10 + (uint32_t)(*c - '0');
          break;
        case RIGHT:
          right = right * 10 + (uint32_t)(*c - '0');
          break;
        }
        break;
      }
      }
    }
    links = link_nodes(links, left, right);  // Link the last element.
  }
  // Find the corner of the grid.
  uint32_t     corner   = UINT32_MAX;
  size_t const n_lights = arr_len(links);
  for (size_t i = 0; i < n_lights; ++i) {
    if (links[i].count == 2) {
      corner = (uint32_t)i;
      break;
    }
  }
  // Sweep the grid to assign the coordinates, and find the max coords.
  int32_t max_coords[2] = {0};
  int32_t(*pos)[2]      = NULL;
  void *visited = NULL, *queue = NULL;
  arr_resize(pos, n_lights);
  for (size_t i = 0; i < 2; ++i) {
    max_coords[i] = sweep_coord(links, pos, corner, i, &visited, &queue);
  }
  {  // Find the middle light and assign to output.
    int32_t const x_middle = (max_coords[0] + 1) / 2, y_middle = (max_coords[1] + 1) / 2;
    bool          found = false;
    for (size_t i = 0; i < n_lights; ++i) {
      if (pos[i][0] == x_middle && pos[i][1] == y_middle) {
        *out_middle_light = (uint32_t)i;
        found             = true;
        break;
      }
    }
    REQUIRE(found);
  }
  // Compute the relative positions of placmenets.
  int32_t const        x1  = placements[1].x - placements[0].x;
  int32_t const        y1  = placements[1].y - placements[0].y;
  int32_t const        x2  = placements[2].x - placements[0].x;
  int32_t const        y2  = placements[2].y - placements[0].y;
  int32_t const        cx1 = pos[placements[1].id][0] - pos[placements[0].id][0];
  int32_t const        cy1 = pos[placements[1].id][1] - pos[placements[0].id][1];
  int32_t const        cx2 = pos[placements[2].id][0] - pos[placements[0].id][0];
  int32_t const        cy2 = pos[placements[2].id][1] - pos[placements[0].id][1];
  static const int32_t rot_mat_candidates[8][4] = {
    {1, 0, 0, 1},
    {-1, 0, 0, 1},
    {1, 0, 0, -1},
    {-1, 0, 0, -1},
    {0, 1, 1, 0},
    {0, -1, 1, 0},
    {0, 1, -1, 0},
    {0, -1, -1, 0},
  };
  int32_t const *rotmat = NULL;
  for (size_t i = 0; i < 8; ++i) {
    int32_t const *mat = rot_mat_candidates[i];
    if (x1 == (mat[0] * cx1 + mat[1] * cy1) && y1 == (mat[2] * cx1 + mat[3] * cy1) &&
        x2 == (mat[0] * cx2 + mat[1] * cy2) && y2 == (mat[2] * cx2 + mat[3] * cy2)) {
      rotmat = mat;
      break;
    }
  }
  REQUIRE(rotmat);
  int32_t const qx    = pos[query][0] - pos[placements[0].id][0];
  int32_t const qy    = pos[query][1] - pos[placements[0].id][1];
  out_query_coords[0] = rotmat[0] * qx + rotmat[1] * qy;
  out_query_coords[1] = rotmat[2] * qx + rotmat[3] * qy;
  out_query_coords[0] += placements[0].x;
  out_query_coords[1] += placements[0].y;
  // Clean up.
  arr_free(links);
  arr_free(pos);
  arr_free(visited);
  que_free(queue);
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

void register_2026_day_6(Case **tests, Case **benches)
{
  REQUIRE(arr_push(*tests, ((Case) {"2026_day_6_part_1_and_2", t_part_1_and_2})) == OK);
  REQUIRE(arr_push(*benches, ((Case) {"2026_day_6_part_1_and_2", b_part_1_and_2})) == OK);
}
