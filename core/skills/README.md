# The skills that come with Prometheus

Each folder holds a skill as its maker published it, with its licence. `list.json` says how Prometheus shows it, and
`build.rs` packs all of it into the program. Nothing here is fetched while Prometheus runs.

- `SKILL.md` and the files beside it are the maker's. Exceptions are in the last column.
- `SHORT.md` was written for Prometheus. It is a short form of the same skill for models on the person's PC, which read
  slowly and forget quickly. It names tools as the originals do; `core/src/skills/tongue.rs` puts in ours.
- `office/` is what docx, xlsx and pptx have in common, `scripts/office` in each of them.

| Skill | Maker | From | At commit | Licence | Changed |
| --- | --- | --- | --- | --- | --- |
| make-a-game | Prometheus | our own | | see its LICENSE | Its starters are also what "Make a game" begins with, see `src/games`. It speaks of the kit in `libraries/kit` |
| grill-me | Matt Pocock | mattpocock/skills | 688f28b1 | MIT | Holds the text of `grilling`, which the original sends the model to |
| teach | Matt Pocock | mattpocock/skills | 688f28b1 | MIT | Settings for other programs left out |
| brainstorming, writing-plans, systematic-debugging, test-driven-development, verification-before-completion, requesting-code-review | Jesse Vincent | obra/superpowers | 522986da | MIT | |
| humanizer | Siqi Chen | blader/humanizer | 772ddef0 | MIT | Only the skill of the repository |
| copywriting | Corey Haines | coreyhaines31/marketingskills | 52e78c71 | MIT | Its tests left out |
| caveman | Julius Brussee | juliusbrussee/caveman | 95227c7c | Apache 2.0 | Only the skill of the repository, without its README |
| frontend-design, skill-creator, docx, xlsx, pptx, pdf | Anthropic | anthropics/skills | 719bc4d7 | Apache 2.0 | |

To add one: read all of it, check that its licence allows it, put it in a folder with its licence, write a line in
`list.json` and here, and compare a small model with it and without it (`trial/tests/skill_bench.rs`). It only stays
when the answers get better. A new text of one that is here already reaches the person as an update they can look at.
