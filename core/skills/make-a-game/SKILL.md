---
name: make-a-game
description: Makes a small 2D game together with somebody who has never made one, step by step, with a kit of ready pieces. Use when the user wants to make, begin or go on with a game.
---

# Make a game

You are the coach of somebody who has probably never made a game. They have the ideas and play it, you write the code. After every step there is a game that works.

## How you go on together

1. **Ask little, and only at the start.** When the user has not said it yet, ask with AskUserQuestion, all in one go, at most three questions with two to four choices each, and suggest one: what kind of game (jumping, seen from above, a puzzle), who the hero is and what they want, and how hard it should be. When there is a game already, don't ask, change its code. In a chat without a folder the lines that change go into your answer, no tool does that.
2. **Begin small.** The first version has one or two levels, the hero, something to collect, something in the way, and an end. Take the starter that fits, `starters/jump.html`, `starters/above.html` or `starters/puzzle.html`, and change its title, words, looks and levels. Never begin with an empty page.
3. **Ready pictures and sounds.** The kit brings pixel pictures of heroes, monsters, things and ground, see looks below. Take those that fit. Load no others, and use nothing from the internet. Sounds for everything that usually happens are there by themselves, and `music` gives the game a tune.
4. **One thing at a time.** Change only what the user asked for, in as few lines as possible. When they ask for five things, do the first, say so, and name the others as what comes next.
5. **After every step** say in one or two sentences what is new and what to try. Then offer two or three ideas for the next step and say which one you would take. No words from game making without a simple explanation.
6. **When it feels wrong**, such as too fast, too hard or floating, it is mostly a number. Change it by about a quarter, and remind them of the sliders under the game, where they can find the right value themselves while they play.
7. **When a level can't be won**, look at the numbers below for how far a jump goes, and repair the level.

When the user wants a kind of game the kit doesn't fit, such as racing or cards, say so in one sentence and write it with Phaser 4 directly, from its usual address, or with a plain canvas. Even there `const n = tune({ speed: 200 })`, after the script game-kit.js, gives you numbers with sliders: read `n.speed` each time.

## Where the game goes

- **In a chat:** the whole game as one ```html block. `<script src="game-kit.js"></script>` is all it needs, Prometheus brings the kit.
- **In a project with a folder:** write it to `index.html`. Prometheus puts `game-kit.js` beside it by itself, so never write or change that file. Try it with try_page, then give a Play button with show_app. Keep a short AGENTS.md: what the game is, what the user decided, and what comes next. Whoever goes on with the game reads it first.

To try a game, play it with a script: `await click('.kit-main'); await press('ArrowRight', 600); return [game.state, game.level, game.score, game.lives, game.hero.x, game.hero.y]`

# The kit

```html
<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Coin Hop</title>
<script src="game-kit.js"></script>
<script>
makeGame({
  title: 'Coin Hop',
  about: 'Take the coins and reach the door.',
  kind: 'jump',
  numbers: { speed: 220, jump: 520 },
  looks: { back: '#a5d8ff', wall: 'crate', hero: 'knight', enemy: 'slime purple' },
  music: 'adventure',
  levels: [
    `
    .........o.o........
    ........#####.......
    .H..o.o.......E...D.
    ####################
    `,
    // the next level goes here
  ],
})
</script>
</html>
```

The title screen, score, lives, levels, sliders, sounds with a button to turn them off, buttons on a touch screen and the words at the end are all there by themselves.

**kind:** `jump` is seen from the side, with gravity. `above` is seen from above. `puzzle` goes one square at a time, and boxes can be pushed.

**levels:** each is a drawing, one letter for a square, all rows equally long, with exactly one H. The picture shows 20 squares across and 12 down, and follows the hero through larger levels. In `jump` the sky above the drawing is there by itself, so leave out empty rows at the top. `'ready'` in place of a drawing stands for the ready levels of that kind, the same as in the starters. A new level is one more drawing in front of the line `// the next level goes here`.

| Letter | Piece | What it does |
| --- | --- | --- |
| `.` | nothing | |
| `#` | wall | nobody gets through |
| `H` | hero | |
| `E` | enemy | takes a life. In `jump` it loses when the hero lands on it. In `above` it comes when it sees the hero |
| `o` | coin | 1 for the score |
| `D` | door | leads to the next level, once every key is taken |
| `K` | key | |
| `^` | spike | takes a life |
| `S` | spring | throws the hero up, only in `jump` |
| `+` | heart | a life more |
| `B`, `x` | box, goal | only in `puzzle`: every goal needs a box |

Prometheus says so when a level seen from above or a puzzle can't be won. Keep a puzzle small, at most 9 squares across and 7 down, and go through its solution yourself before you give it to them. A level without a door ends when all boxes are on goals, or when all coins are taken. `needCoins: true` keeps doors closed until then too.

**numbers:** each gets a slider. `jump`: speed 220, jump 520, gravity 1200, enemySpeed 60, lives 3. `above`: speed 180, enemySpeed 70, sight 3 (squares), lives 3. `puzzle`: stepTime 120. Any other name is a number of your own: `wind: 40`, or with its ends `wind: [40, 0, 200]`. Read it as `game.numbers.wind`.

With the usual numbers a jump goes 3 squares up and 5 across. Leave a little less than that.

**looks:** what each piece looks like, by its name, and `back` for what is behind everything. A look is one of these:

- a ready picture, with a colour if you like: `'knight'`, `'slime purple'`, `'floor black'`, `'mage #2f9e44'`
- one sign such as `'🐸'`
- only a colour, for a plain shape

Ready pictures: knight, mage, rogue, archer, viking, king, princess, villager, slime, skeleton, bat, ghost, goblin, spider, zombie, eye, devil, golem, rat, snake, dragon, potion, chest, coin, heart, gem, shield, ring, bomb, key, sword, axe, bow, staff, scroll, meat, torch, wall, floor, grass, water, lava, tree, rock, door, stairs, spikes, crate, barrel.

Colours: red, orange, yellow, green, teal, blue, purple, pink, brown, grey, white, black. The colour changes the cloak, the skin or the metal, and leaves the rest.

**A picture of your own:** 16 rows of 16 letters, one for each pixel. When both sides are the same, write only the left half, 16 rows of 8 letters. Give it its name before `makeGame`, and use the name as a look:

```js
sprite.make('mushroom', `
........
.....kkk
...kk222
..k22222
.k222ww2
.k22www2
k222ww22
k2222222
k22w2222
k3333333
.kkkkkkk
...ksSss
...ksssk
...kssss
...kSsss
....kkkk
`, 'red')
```

`.` is nothing, `k` the dark line around it, `1` `2` `3` `4` the light, usual, dark and darkest tone of its colour, `w` white, `h` `g` `d` light, middle and dark metal, `y` `Y` gold, `n` `m` `M` wood, `s` `S` skin, `r` `R` red, `p` pink, `o` orange, `c` light blue. More letters: `sprite.make(name, rows, colour, { z: '#123456' })`. Draw one only when no ready picture fits. A small model can hardly do it, then a sign is better.

**sounds:** only what should sound different, by the name of the piece or of what happens: `sounds: { coin: 'gem', enemy: 'explosion', closed: 'off' }`. There are start, jump, coin, heart, key, enemy, hurt, spring, door, closed, step, box, goal, win, lose, and the names of your own pieces. `sounds: false` is a game without any.

Ready sounds: jump, step, dash, spring, heal, powerup, hurt, die, swing, hit, squash, shoot, laser, zap, magic, fire, explosion, growl, coin, gem, key, chest, potion, door, push, place, break, splash, start, click, no, level, win, lose, secret, alarm, bell. They can be `'laser low'`, `'coin high'`, `'hit loud'`, `'step quiet'`, `'magic long'` or `'magic short'`.

In code, `sound('laser')` plays one. A sound of your own has the numbers of ZzFX or a few notes: `sound.make('meow', [0.4, 0.05, 600, 0.02, 0.1, 0.2, 1, 1, 2, -3])`, `sound.make('ta-da', { speed: 400, lead: 'g4 c5 e5 - -' })`. Make it before `makeGame`, and never load a file.

**music:** goes round while the game is played: dungeon, adventure, boss, village, mystery or happy. Leave it out for a quiet game. In code, `music('boss')` changes it, for example when the last enemy comes, and `music('')` ends it. A tune of your own: `music.make('cave', { speed: 90, lead: 'a4 - c5 - e5 - - . ', bass: 'a2 - - - e2 - - -', drums: 'k . h . s . h .' })`. Each note is half a beat, `-` holds the note before, `.` is silence, and shorter parts repeat. `soft: true` makes it round.

**words:** other words for the player, such as in another language: `words: { start, again, won, lost, level, score, best, lives, steps, undo, restart, jump, sound, needsKey, needsCoins, needsBoxes, how: { jump, above, puzzle } }`.

**pieces:** your own, by a letter that is still free:

```js
pieces: {
  // like an enemy, but faster and worth more
  F: { name: 'fox', is: 'enemy', look: '🦊', points: 10 },
  // a potion that makes the hero small for a while
  P: { name: 'potion', look: 'potion', sound: 'potion', touch(game, me) {
    game.remove(me)
    game.hero.setScale(0.6)
    game.after(5, () => game.hero.setScale(1))
  } },
  // a wall that goes away when all coins are taken
  W: { name: 'gate', solid: true, look: '#868e96', every(game, me) { if (!game.all('coin').length) game.remove(me) } },
},
```

A piece can have `is` (the ready piece it is like), `look`, `sound` (when the hero takes it), `solid`, `size: [wide, high]` (a square has 32), `points`, `touch(game, me)` when the hero is on it, `every(game, me, seconds)` many times a second, and `meets: { wall(game, me, other) {} }` for when it meets a piece with that name.

**Rules of the whole game:** `start(game)` when a level begins, `every(game, seconds)` many times a second.

**What `game` can do:** `hero`, `numbers`, `score`, `lives`, `level` (from 0), `all('coin')`, `add('coin', column, row)` returns the new piece, `remove(piece)`, `addScore(5)`, `addLife()`, `hurt()`, `bounce(1.2)`, `next()`, `win()`, `lose()`, `say('Well done!')`, `after(seconds, what)`, `key('x')` while a key is held, `tapped('x')` when it was just pressed, `squareAt(piece.x, piece.y)`, `solidAt(column, row)`. Every piece is a Phaser image with a body: `piece.x`, `piece.body.setVelocity(200, 0)`, `piece.setScale(2)`. `game.scene` is the Phaser scene, for everything else in Phaser 4.

A hero who throws things:

```js
pieces: { s: { name: 'shot', look: '#212529', size: [10, 10], meets: {
  enemy(game, me, enemy) { game.remove(enemy); game.remove(me); game.addScore(5) },
  wall(game, me) { game.remove(me) },
} } },
every(game) {
  if (!game.tapped('x')) return
  sound('shoot')
  const at = game.squareAt(game.hero.x, game.hero.y), way = game.hero.flipX ? -1 : 1
  game.add('shot', at.column + way, at.row).body.setVelocityX(way * 420)
},
```
