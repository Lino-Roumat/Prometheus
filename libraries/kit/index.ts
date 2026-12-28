// The game kit: a small game in a few lines, with everything around it. It stands on Phaser, which is there before it.
// How a game is written for it: core/skills/make-a-game/SKILL.md.

import type PhaserHere from 'phaser'
import { music, sound } from '../sounds'
import { sprite } from '../sprites'
import { Game, piecesOf, type Kind, type Told } from './game'
import { Keys } from './keys'
import { levelsOf, troubleIn } from './levels'
import { SQUARE } from './looks'
import type { Given } from './numbers'
import { LETTERS } from './ready'
import { READY_LEVELS } from './ready-levels'
import { Screen } from './screen'
import { beingMade, tune } from './tune'
import { NOISES } from './usual'
import { whyLost } from './winnable'
import { words as own } from './words'

declare global {
  interface Window {
    Phaser: typeof PhaserHere
    makeGame: (told: Told) => Game
    sprite: typeof sprite
    sound: typeof sound
    music: typeof music
    tune: (numbers: Record<string, Given>) => Record<string, number>
    game?: Game
  }
}

const NUMBERS: Record<Kind, Record<string, Given>> = {
  jump: { speed: 220, jump: 520, gravity: 1200, enemySpeed: 60, lives: 3 },
  above: { speed: 180, enemySpeed: 70, sight: 3, lives: 3 },
  puzzle: { stepTime: 120 },
}
/** The most squares the picture shows at once. A larger level is followed by the camera. */
const SEEN = { wide: 20, high: 12 }
/** A jump needs some room, however few rows were drawn. */
const LEAST = { jump: 10, above: 1, puzzle: 6 }

function makeGame(told: Told): Game {
  const kind = told.kind ?? 'jump'
  if (!NUMBERS[kind]) throw new Error(`There is no kind "${kind}". There are: ${Object.keys(NUMBERS).join(', ')}.`)
  const words = { ...own, ...told.words }
  const { pieces, letters } = piecesOf(told, LETTERS)
  // models put `coin: 'bell'` right into makeGame, where nobody would ever look for it
  for (const [name, says] of Object.entries(told)) if (typeof says === 'string' && (NOISES[name] || pieces[name])) reportError(new Error(`makeGame has no "${name}". A sound stands in sounds: { ${name}: '${says}' }, and a look in looks: { ${name}: '${says}' }.`))
  document.title = told.title ?? document.title

  const keys = new Keys((acts) => {
    // whoever still jumps when the game ends doesn't mean to begin again
    if ((game.state === 'title' || (game.state === 'over' && screen.calm)) && (acts.includes('go') || acts.includes('jump'))) game.begin()
  })
  const screen = new Screen(words, keys, kind)
  const numbers = tune({ ...NUMBERS[kind], ...told.numbers }, words, (name, now) => {
    if (name === 'lives') game.lives = now
  })
  const levels = levelsOf(told.levels, READY_LEVELS[kind])
  const trouble = troubleIn(levels, letters)
  const game = new Game(told, kind, trouble.good, numbers, pieces, letters, keys, screen, words)
  window.game = game
  // all of it is told, and the game still begins with the levels that can be played
  trouble.words.forEach((t) => reportError(new Error(t)))
  if (!game.levels.length) return game
  // it takes a moment, so the game is there first
  if (beingMade()) setTimeout(() => levels.forEach((level, n) => {
    const why = whyLost(level, kind)
    if (why) reportError(new Error(`Level ${n + 1} can’t be won: ${why}.`))
  }), 300)

  const most = (of: 'wide' | 'high') => Math.max(...game.levels.map((l) => l[of]))
  const [wide, high] = kind === 'puzzle' ? [Math.max(8, most('wide')), Math.max(LEAST.puzzle, most('high'))] : [Math.min(SEEN.wide, most('wide')), Math.min(SEEN.high, Math.max(LEAST[kind], most('high')))]
  const phaser = new window.Phaser.Game({
    // a drawing that others can look at, so Prometheus can tell whether the game moves
    type: window.Phaser.CANVAS,
    parent: screen.stage,
    width: wide * SQUARE,
    height: high * SQUARE,
    pixelArt: true,
    banner: false,
    audio: { noAudio: true },
    input: { keyboard: false },
    autoFocus: false,
    scale: { mode: window.Phaser.Scale.FIT, autoCenter: window.Phaser.Scale.CENTER_BOTH },
    physics: { default: 'arcade', arcade: { gravity: { x: 0, y: 0 } } },
    scene: {
      create(this: Phaser.Scene) { game.create(this) },
      // after a pause of the window nobody should fall through the floor
      update(_: number, ms: number) { game.update(Math.min(ms, 50) / 1000) },
    },
  })
  // the sliders below take some of its room
  new ResizeObserver(() => { if (phaser.isRunning) phaser.scale.refresh() }).observe(screen.stage)
  screen.cover(told.title ?? '', [told.about ?? ''], words.how[kind], words.start, () => game.begin())
  return game
}

window.makeGame = makeGame
/** The ready sprites, for pieces that draw something by themselves. */
window.sprite = sprite
/** The ready sounds and the music, for whatever else can happen in a game. */
Object.assign(window, { sound, music, readySound: sound, readyMusic: music })
/** For a game that is written without `makeGame`: its numbers, with sliders. */
window.tune = (numbers) => tune(numbers, own)
