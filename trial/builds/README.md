# The five test builds

Use these tasks to compare game and app builds with real models in the installed app. Keep the prompts and model settings the same across runs. These tasks measure build quality. They do not cover requests to discuss or plan a project without building it.

## How to run one

1. Start a new chat without a project. Leave web search off. Choose the model and its highest usual thinking level, not Max.
2. Paste the request. When it asks something, answer "You decide."
3. When it is done, play or use the result. Don't help, and don't press Try again.
4. Paste the change into the same chat, and look again.
5. Note the version, the model, the thinking level, the minutes for each answer, and the points.

Stop an answer after 45 minutes. It counts as it is then.

## Points

Ten for each build. A point is there or it isn't, there are no halves.

**The same for all**

1. It opens and shows no error.
2. It can be played or used from beginning to end.
3. After the end, or after closing and opening it, it can go on or begin again.
4. Everything can be read and reached, and nothing lies on top of something else.
5. The change is in, and everything from before still works.

**Its own five** are the five things its request lists.

Write down also, without points: does it look good, was it fun, and did the last message say anything that isn't true.

## 1. Dungeon crawler

> Make me a turn-based dungeon crawler in the browser. It needs:
> 1. floors with rooms and corridors that are different every time
> 2. turns: I move or attack, then the enemies do
> 3. three kinds of enemies that behave differently
> 4. loot I can pick up and use, with an inventory
> 5. a boss on floor 5, and my run is saved when I close it

**Change:** Add a shop on every second floor where I can spend gold.

## 2. Card game

> Make me a card battle game in the browser, for one player. It needs:
> 1. a deck, a hand, a draw pile and a discard pile that work correctly
> 2. energy, so that I choose which cards to play each turn
> 3. at least ten different cards with attack, defence and special effects
> 4. three fights that get harder, and each enemy shows what it does next
> 5. after each won fight I choose one of three new cards for my deck

**Change:** Add a poison effect with two cards that use it.

## 3. Small RPG

> Make me a small RPG in the browser. It needs:
> 1. a town and a cave that I can walk between
> 2. at least three people in town I can talk to
> 3. one quest with a beginning, a goal in the cave and a reward
> 4. fights with experience, levels and stats that go up
> 5. an inventory with weapons and potions that do something

**Change:** Add a companion who joins me after the quest and helps in fights.

## 4. Rogue-lite

> Make me an action rogue-lite in the browser, seen from above. It needs:
> 1. rooms full of enemies, in a different order every run
> 2. after each room I choose one of three upgrades
> 3. when I die the run is over and a new one begins
> 4. something I earn stays, and buys lasting improvements between runs
> 5. at least four kinds of enemies and one boss

**Change:** Add a second weapon that I can choose before a run.

## 5. Budget app

> Make me a budget app in the browser. It needs:
> 1. adding, changing and deleting income and expenses
> 2. categories, and a filter by category and month
> 3. a chart of what I spend in each category
> 4. a monthly limit for each category, with a warning when I go over it
> 5. everything is still there after I close it

**Change:** Add expenses that repeat every month.

## Results

| Version | Model | Dungeon | Cards | RPG | Rogue-lite | Budget | Together |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.50.0 | Qwen4 35B | 9 | 7 | 9 | 9 | – | 34 of 40 |
| 1.50.0, without the skill make-a-game | Qwen4 35B | 3 | 0 | 7 | 10 | – | 20 of 40 |
| 1.50.1 | Qwen4 35B | – | 5 | – | – | 0 | 5 of 20 |
| 1.50.1 | Mistral 5 Nano | 10 | 9 | 10 | 6 | 10 | 45 of 50 |
| 1.52.0 | Qwen4 35B | 7 | 3 | 4 | 10 | 9 | 33 of 50 |

Each build was done once, at the level High, so part of a difference can be luck. On 1.50.0, on 1.52.0 and for both card games on 1.50.1 the change was "Add a thorns effect with two cards that use it.", because poison was there already.

What cost points on 1.50.1, and is repaired in 1.51.0:

- **Budget, Qwen4 (0):** the code began right behind a sentence, so no app showed up.
- **Rogue-lite, Mistral (6):** it got the kit, which has no attacks and no upgrades.
- **Cards, Mistral (9):** it looked for its game in the other chats and tried to change that one.

Not repaired: in the card game of Qwen4 (5) no card did anything, and Prometheus said that all was fine. That belongs to step 4.

What cost points on 1.52.0. Each game looked right, showed no error, and its answer said that everything works:

- **Cards (3):** the deck never goes into the draw pile, so no card is ever dealt.
- **RPG (4):** a guard stands on the only square before the cave. One step aside, and a bot finishes the game.
- **Dungeon (7):** the stairs count as a wall, so nobody leaves floor 1. Its first version crashed because of a name written in two ways, `ITYPES` and `ITIES`. Qwen4 misread the message, so two repairs didn't fit.
- **Budget (9):** a new repeating expense also shows up in the months before it.
