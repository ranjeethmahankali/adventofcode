#include "case.h"

void register_2021_day_1(Case **tests, Case **benches);
void register_2021_day_2(Case **tests, Case **benches);
void register_2021_day_3(Case **tests, Case **benches);

void register_2021(Case **tests, Case **benches)
{
  register_2021_day_1(tests, benches);
  register_2021_day_2(tests, benches);
  register_2021_day_3(tests, benches);
}
