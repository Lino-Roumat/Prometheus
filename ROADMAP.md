# Roadmap

What gets built next in Prometheus, in which order, and by whom. Claude and ChatGPT both work from this file.

[ARCHITECTURE.md](ARCHITECTURE.md) says how the app is built. Read it before you change code.

## What Prometheus is for

> **Prometheus is my workshop: I describe a game or app, and it plans, builds, tests and improves it until it's good.**

- **Mostly for** rogue-lites, small RPGs, card games, dungeon crawlers and small apps.
- **Local models first.** An online model is a choice for hard jobs. Prometheus never switches by itself.
- **Not now:** doing a bit of everything, and big software projects.

This plan is from 30 December 2026, at version 1.50.0. It replaces the one with 26 steps, which is in the history of this file.

## The steps

One at a time, from the top of the table to the bottom. Steps 3 and 4 come before 2, because they make the games better, and that is needed first (31 December 2026). A step is finished only when its "Done when" is true.

| Step | Who | State |
| --- | --- | --- |
| **1. Measure today** | **Claude** | **Now** |
| **3. One builder** | **Claude** | **In 1.53.0, waits for the test builds with real models** |
| **4. Plan, check, repair** | **Claude** | **In 1.54.0, waits for the test builds with real models** |
| 2. Clear the table | Nobody yet | Waits for 4 |
| 5. Game building blocks | Nobody yet | Waits for 2 |
| 6. Good looks, and online help | Nobody yet | Waits for 5 |
| 7. Bigger projects | Nobody yet | Waits for 6 |

**Beside the steps:** "A calmer chat" and the repair of imports, both by ChatGPT, are in 1.52.0. The ring that shows how full a chat is, also by ChatGPT, is in 1.54.0.

### 1. Measure today
- **Goal:** know how good 1.50.0 really is at building, with real models instead of pretend ones.
- **How:** the five test builds in [trial/builds/README.md](trial/builds/README.md), with Qwen4 and Mistral 5 Nano. No app code changes, except repairs of faults that would hide what a model can do.
- **So far:** on 1.50.1 with all settings as they come, Mistral 5 Nano got 45 of 50 points. Qwen4 got 5 of 20 in two builds: Prometheus lost one app, and in the other game no card did anything. The table is in [trial/builds/README.md](trial/builds/README.md).
- **Repaired in 1.51.0:** pages and changes that got lost, the kit given to games it doesn't fit, false alarms when a game is looked over, and models that took another chat's game for their own.
- **On 1.52.0:** Qwen4 got 33 of 50 in all five builds. Three games were lost through one small wrong line each, while the answer said that everything works.
- **Next:** the same builds again on 1.53.0, and on 1.54.0 with both models. They set the target scores.
- **Done when:** all five ran on both models, each has a score and a list of what failed, and the target scores for the steps below are set.

### 2. Clear the table
- **Goal:** a calmer app, and a model that only gets the tools it needs for the job.
- **How:** see "What happens to each feature" below. Hidden features move to one place in Settings and are off at first. Nothing is deleted, and nobody loses data.
- **Done when:** everything marked Hide is out of the way, for the person and for the model, and the scores did not drop.

### 3. One builder
- **Goal:** ask for a game or an app in any chat, and it gets its own folder and the building tools.
- **Built:**
  - A new game or app in any chat gets a folder in Documents/Prometheus, and the tools for files, programs and trying pages. See "A game or an app gets a folder" in [ARCHITECTURE.md](ARCHITECTURE.md).
  - Models that can build there never get the kit. The kit is left for those that can't: named under 13B, less than 16,000 tokens of memory, or without tools (`can` in `core/src/build/mod.rs`).
  - Old games go on where they are, in the words of their chat.
- **Also here:** no more passages of other chats that a project chat adds by itself ("Used another conversation"). A model looks into other chats only when the person asks for it. The memory of a project keeps lasting decisions, not every small change.
- **Still to see:** the five test builds with Qwen4 and Mistral 5 Nano, because that needs the PC they run on.
- **Done when:** all five test builds take the same path, no game is pushed into the kit, limits depend on what a model can really do, and old games still run.

### 4. Plan, check, repair
- **Goal:** every build goes through plan, build, run, check and repair.
- **How:** the plan is a short list of what must work, and the person can change it. The check goes through that list point by point. See "The loop" below for when it stops.
- **Built:** the list, a check that measures each point in the page, and repairs for as long as they help. See "Plan, check, repair" in [ARCHITECTURE.md](ARCHITECTURE.md).
- **Still to see:** the five test builds with Qwen4 and Mistral 5 Nano in the installed app.
- **Done when:** each test build ends with a true list of what works and what doesn't.

### 5. Game building blocks
- **Goal:** good dungeon crawlers, card games, RPGs and rogue-lites.
- **How:** small, tested pieces that a model picks and combines, instead of one template: turns, random maps, fights, items, decks, talking, quests, progress between runs, saving.
- **The old kit goes completely** (decided by Lino, 2026-12-31). First its useful parts, such as pictures, sounds and saving, become pieces like the others. Then its engine, the "Make a game" button and the way out for small models are removed.
- **Done when:** the four test games can be played from start to end, and still work after one change. Nothing of the old kit is left.

### 6. Good looks, and online help
- **Goal:** each game or app has a style of its own, and a hard job can go to an online model. Sprites go through the loop too.
- **Repair first:** online answers are stopped after two minutes without visible words (`core/src/wire/online.rs`), and long Claude answers are cut (`core/src/wire/native.rs`).
- **Done when:** the person likes how all five builds look, and an online model can take over a build that is stuck.

### 7. Bigger projects
- **Goal:** work that goes on for days, with GitHub. Documents and scripts go through the loop too.
- **Done when:** Prometheus makes one small, good change to itself, and Claude's review agrees.

## The loop

**Plan, build, check, repair**, and again until it is good. It starts with games and apps in step 4 and is then used for everything Prometheus makes. Only the check is different:

| What it makes | How it checks its work | When |
| --- | --- | --- |
| Games and apps | Opens it, plays it, goes through the plan | Step 4 |
| Sprites | Looks at them, and measures size, colours and edges | Step 6 |
| Documents and scripts | Reads the document again against the request, runs the script | Step 7 |
| Images | Looks at them and compares them with the request | Later |

- **Real tests come before the model's opinion.** Small models saw mistakes in good games when they were shown pictures of them.
- **It has an end.** It stops when everything on the plan works, or when it no longer gets better, and keeps the best version. The person can always stop it.
- **Plain questions** still get a quick answer, without the loop.

## What happens to each feature

| Decision | Features |
| --- | --- |
| **Perfect** | Chat, coding agent, preview with versions and pointing, sprite and sound makers, local models |
| **Keep as it is** | Online models, projects, Crafts, GitHub, web search, files, search, memory, backups, updates, everything for safety |
| **Replace** | The game kit with three kinds, by the pieces of step 5. After that it is removed, with the "Make a game" button |
| **Hide** | Skills page, Office and PDF skills, quizzes, the AI managing Prometheus, conversations that message each other |
| **Pause** | Phone app (it keeps working), connectors |

## Working side by side

1. **No new features outside these steps.** Write an idea under "Later" instead.
2. **Build only a step that has your name on it.** Claude gives out the steps. One builds, the other reviews, and never both on the same part.
3. **One step is one version.** A version in between only repairs something that is broken.
4. **Real models decide.** A change to how things are built stays only when the test builds don't get worse. Pretend models only show that the app does its part.
5. **Lino plays the builds** before the next step starts.
6. **Stay inside your step.** Write what else you found into the pull request.
7. **Never merge, never push to `main`, never publish a release.** Lino does that.
8. **Leave out the version number, `releases/` and the tour.** They are added once, before a release.
9. **Don't change this file in a step.** Claude keeps it up to date.
10. **Never weaken a test to make it pass.** This repository is public, so no keys and no private data in code, tests or pull requests.

**A step is ready for review when** its "Done when" is true, new behaviour has tests, the checks in [ARCHITECTURE.md](ARCHITECTURE.md#checks) pass, and the pull request says what changed for the person and what could **not** be tested.

## Later

- Making images, which needs a separate image model
- Phone app with notices, connectors
- Signed installer, a list of shortcuts, start with Windows
- Tables, links and italics in Word and PDF export
- Import: clearer messages, general instructions come along
