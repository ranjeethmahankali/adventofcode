// Made-up year with fake cases, for exercising the harness and the build. Not puzzles.

#include "case.h"

void register_0000_day_1(Case **tests, Case **benches);
void register_0000_day_2(Case **tests, Case **benches);

void register_0000(Case **tests, Case **benches)
{
  register_0000_day_1(tests, benches);
  register_0000_day_2(tests, benches);
}
