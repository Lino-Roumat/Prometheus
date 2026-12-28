# The game kit

What a page gets for `<script src="game-kit.js"></script>`: the engine [Kaplay](https://kaplayjs.com) (MIT), and around it
pictures, sounds, music, levels written as text, and a few parts that most small games need. `libraries/parts/game-kit.js`
puts it together. The ready games in `core/src/games/ready/` show how it is used.

- **Pictures** (`pictures/`) are by Kenney (https://kenney.nl), CC0. `pictures.json` says how big each is in tiles, where it
  sits in one, and which frames are which move. The same name means the same thing in both looks. Those made of pixels were
  made six times bigger with hard edges.
- **Sounds** come from [plinkfx](https://github.com/maximilianfeix/plinkfx) (MIT, the sounds CC0), written as numbers.
- **Music** is ours, in `sounds.js`.
