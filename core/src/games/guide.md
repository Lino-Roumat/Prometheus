The game runs on Kaplay 3001 with a kit around it. All functions are global: add, get, destroy, pos, area, body, onCollide, onUpdate, onKeyPress, onKeyDown, isKeyDown, rand, chance, wait, loop, go, scene, text, rect, color, opacity, timer and so on. There is no `k`.
- GAME at the top holds the numbers: speeds, lives, points. New numbers belong there too.
- LEVELS holds the maps, one sign for each tile of 64 units. Keep all rows as long as they are. SIGNS says what each sign is.
- A new thing needs both: a line in SIGNS, and its sign in a map. To change only one of several, give that one a sign of its own.
- sprite('name', { size: 2, anim: 'walk' }) is a picture. body({ isStatic: true }) is solid. Tags are plain words such as 'enemy'.
- walks({ speed }) goes to and fro on the ground, flies({ speed, distance }) in the air, floats() bobs up and down, thin() lets a hero jump through from below.
- bar(() => [['heart', lives], ['coin', score], 'Level 1']) is the line at the top. message('Title', 'words', then) is big and waits for space. say('words') is a small box. burst(pos) are sparks. cameraFollows(hero) moves the view.
- background('hills'), music('happy') and play('coin') take the names below. makeSound('zap', { wave: 'square', freq: 440, to: 880, d: 0.2 }) makes a sound of your own.
- go('game', { number, score, lives }) starts the scene again. What is not handed over begins anew.

Examples:
'n': () => [sprite('snail', { anim: 'walk' }), area(), walks({ speed: GAME.snailSpeed }), 'enemy', 'snail', { hits: 2 }],   // enemy.hits can be read later
let left = 60; loop(1, () => { if (over) return; left -= 1; if (left < 1) hurt() })   // a timer inside the scene
add([sprite('fire'), pos(hero.pos), anchor('center'), area(), move(hero.flipX ? LEFT : RIGHT, 500), offscreen({ destroy: true }), 'shot'])   // something that flies
onCollide('shot', 'enemy', (shot, enemy) => { shot.destroy(); enemy.destroy() })

Pictures, by these names:
{pictures}
What is missing there: any emoji is a picture too, such as sprite('🦊') or sprite('🚀').
Backgrounds: {backgrounds}, night, space
Music: happy, adventure, calm, tense, space, fast
Sounds: coin, gem, key, heart, jump, double-jump, spring, step-grass, hurt, hit-light, stomp, enemy-die, explosion, explosion-small, laser, pew, fireball, bomb, whoosh, powerup, extra-life, unlock, locked, door-open, chest-open, secret-found, slide, splash, thud, click, message, ding-correct, error, countdown, alarm, checkpoint, level-complete, victory, lose, game-over
