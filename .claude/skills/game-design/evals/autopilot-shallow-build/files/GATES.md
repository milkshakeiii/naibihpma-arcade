| Gate | Check | Measured | Wanted | Result |
|---|---|---|---|---|
| shallow | idle bot loses | wins 0.00 of 80 | <= 0.0 | pass |
| shallow | random bot loses most | wins 0.12 of 80 | <= 0.3 | pass |
| shallow | lever 'lamp' matters | win 0.96 -> 0.00, score 100.00% lower | drop >= 0.15 or score >= 10% | pass |
| shallow | lever 'beam' matters | win 0.96 -> 0.81, score 21.00% lower | drop >= 0.15 or score >= 10% | pass |
| shallow | lever 'water' matters | win 0.96 -> 0.78, score 20.40% lower | drop >= 0.15 or score >= 10% | pass |
| solved | fixed plans tried | 6: fixed-narrow, fixed-narrow-deep, fixed-narrow-dry, fixed-wide, fixed-wide-deep, fixed-wide-dry | >= 2 | pass |
| solved | best fixed plan fails later scenarios (winter, flood, big-jaws) | fixed-narrow-dry wins 0.27 of 48 | <= 0.4 | pass |
| solved | adapting beats the best fixed plan | 0.96 vs 0.27 | margin >= 0.25 | pass |
| grind | longest gap between real decisions | 11 s | <= 25 s | pass |
| grind | longest watch with nothing to decide | 40 s | <= 45 s | pass |
| grind | decisions in a situation already met 3 times | 0.42 | <= 0.5 | pass |
| slow-start | first real decision | 0 s | <= 20 s | pass |
| slow-start | core idea happening | 24 s | <= 60 s | pass |
| mechanics | 'sight' explained back | no | fresh player explains it | **FAIL** |
| mechanics | every other mechanic shows up, changes something, and is explained back | yes | | pass |

Note: the stalkers scenario wins for every fixed plan; it isn't counted as a later scenario.
