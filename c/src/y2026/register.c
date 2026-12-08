#include "case.h"

void register_2026_day_1(Case **tests, Case **benches);
void register_2026_day_2(Case **tests, Case **benches);
void register_2026_day_3(Case **tests, Case **benches);
void register_2026_day_4(Case **tests, Case **benches);
void register_2026_day_5(Case **tests, Case **benches);
void register_2026_day_6(Case **tests, Case **benches);
void register_2026_day_8(Case **tests, Case **benches);

void register_2026(Case **tests, Case **benches)
{
  register_2026_day_1(tests, benches);
  register_2026_day_2(tests, benches);
  register_2026_day_3(tests, benches);
  register_2026_day_4(tests, benches);
  register_2026_day_5(tests, benches);
  register_2026_day_6(tests, benches);
  register_2026_day_8(tests, benches);
}
