Ready pictures: knight, mage, rogue, archer, viking, king, princess, villager, slime, skeleton, bat, ghost, goblin, spider, zombie, eye, devil, golem, rat, snake, dragon, potion, chest, coin, heart, gem, shield, ring, bomb, key, sword, axe, bow, staff, scroll, meat, torch, wall, floor, grass, water, lava, tree, rock, door, stairs, spikes, crate, barrel.

Colours: red, orange, yellow, green, teal, blue, purple, pink, brown, grey, white, black. The colour changes the cloak, the skin or the metal, and leaves the rest.

**A picture of your own:** 16 rows of 16 letters, one for each pixel. When both sides are the same, write only the left half, 16 rows of 8 letters. Give it a name before drawing it with sprite('mushroom'):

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

Ready sounds: jump, step, dash, spring, heal, powerup, hurt, die, swing, hit, squash, shoot, laser, zap, magic, fire, explosion, growl, coin, gem, key, chest, potion, door, push, place, break, splash, start, click, no, level, win, lose, secret, alarm, bell. They can be `'laser low'`, `'coin high'`, `'hit loud'`, `'step quiet'`, `'magic long'` or `'magic short'`.

In code, `sound('laser')` plays one. A sound of your own has the numbers of ZzFX or a few notes: `sound.make('meow', [0.4, 0.05, 600, 0.02, 0.1, 0.2, 1, 1, 2, -3])`, `sound.make('ta-da', { speed: 400, lead: 'g4 c5 e5 - -' })`. Make it before playing it, and never load a file.
