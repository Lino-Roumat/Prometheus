// A game made of levels and pieces. `makeGame` in index.ts starts it, and what a piece or a rule of the game's own may
// use is what is public here. The guide for models is core/skills/make-a-game/SKILL.md.

import type {} from 'phaser'
import type { Keys } from './keys'
import { isEmpty, type Level } from './levels'
import { BACKS, drawing, inStyle, isSprite, LOOKS, SQUARE, walks } from './looks'
import { Noises } from './noises'
import type { Given } from './numbers'
import { READY } from './ready'
import type { Screen } from './screen'
import { isOn, turn } from '../sounds/player'
import type { Words } from './words'
import { Steps } from './steps'
import { Pusher } from './push'
import { Walker } from './walk'

export type Kind = 'jump' | 'above' | 'puzzle'

/** What a piece is and does. All of it can be left out. */
export interface Piece {
  /** A ready piece that it is like in everything not said here. */
  is?: string
  /** A colour, or a sign such as 🐸. */
  look?: string
  /** What is heard when the hero takes it or something ends it, such as 'potion'. */
  sound?: string
  /** Nobody gets through. */
  solid?: boolean
  /** How wide and high it is for others, in parts of the picture. A square has 32. */
  size?: [number, number]
  /** What it adds to the score. */
  points?: number
  /** The hero is on it. */
  touch?(game: Game, me: PieceOnMap): void
  /** Many times a second. */
  every?(game: Game, me: PieceOnMap, seconds: number): void
  /** It meets a piece with this name. */
  meets?: Record<string, (game: Game, me: PieceOnMap, other: PieceOnMap) => void>
}

export type PieceOnMap = Phaser.GameObjects.Image & {
  body: Phaser.Physics.Arcade.Body | null
  piece: Piece
  /** Where an enemy is going. */
  way?: { x: number; y: number }
}

export interface Told {
  title?: string
  about?: string
  kind?: Kind
  numbers?: Record<string, Given>
  looks?: Record<string, string>
  /** What is heard, by the name of the piece or of what happens. `false` for a game without sounds. */
  sounds?: Record<string, string> | false
  /** Goes round while it is played, such as 'dungeon'. */
  music?: string
  /** The game's own pieces, by the letter that stands for them. */
  pieces?: Record<string, Piece & { name?: string }>
  levels?: (string | string[])[]
  /** The door opens when every coin is taken. */
  needCoins?: boolean
  words?: Partial<Words>
  /** When a level begins. */
  start?(game: Game): void
  /** Many times a second while it is played. */
  every?(game: Game, seconds: number): void
}

/** They are in the middle of their square. The others stand on the ground with their feet. */
const HANGS = new Set(['coin', 'heart', 'key'])
const BEST = 'game-kit best'
/** How long nothing can hurt the hero after something did, in milliseconds. */
const SAFE = 1200

export class Game {
  scene!: Phaser.Scene
  hero!: PieceOnMap
  score = 0
  lives = 0
  /** Counted from 0. */
  level = 0
  /** Steps taken in a puzzle. */
  steps = 0
  state: 'title' | 'play' | 'over' = 'title'
  private on: PieceOnMap[] = []
  private solid = new Set<string>()
  private walls!: Phaser.Physics.Arcade.StaticGroup
  private movers!: Phaser.Physics.Arcade.Group
  private safeUntil = 0
  readonly noises: Noises
  private mover!: Walker | Pusher
  private walking = new Steps()
  private from = { x: 0, y: 0 }
  /** What the level had at its start, so a door knows whether it waits for something. */
  private had: Record<string, number> = {}

  constructor(readonly told: Told, readonly kind: Kind, readonly levels: Level[], readonly numbers: Record<string, number>, readonly pieces: Record<string, Piece>, private letters: Record<string, string>, readonly keys: Keys, private screen: Screen, private words: Words) {
    this.noises = new Noises(told.sounds, told.music)
  }

  // ---- what a game of its own may use ----

  /** Whether a key is held, such as "left", "jump" or "x". */
  key = (name: string) => this.keys.down(name)
  /** Whether it was pressed just now. */
  tapped = (name: string) => this.keys.tapped(name)
  /** The pieces with this name that are still there. */
  all = (name: string) => this.on.filter((p) => p.name === name)
  say = (words: string, seconds?: number) => this.screen.say(words, seconds)
  after = (seconds: number, what: () => void) => this.scene.time.delayedCall(seconds * 1000, what)

  addScore(points = 1) {
    this.score += points
  }
  addLife(more = 1) {
    this.lives += more
  }

  /** Puts a piece on a square. A game may count the squares in parts, such as 3.5. */
  add(name: string, column: number, row: number): PieceOnMap {
    const piece = this.pieces[name]
    if (!piece) throw new Error(`There is no piece "${name}". There are: ${Object.keys(this.pieces).join(', ')}.`)
    const like = piece.is ?? name
    const look = inStyle(piece.look ?? this.told.looks?.[name] ?? this.told.looks?.[like] ?? LOOKS[like] ?? '#868e96', this.told.looks)
    const at = (n: number) => (n + 0.5) * SQUARE
    const key = drawing(this.scene, name, like, look, piece.solid ? [this.solidAt(column, row - 1), this.solidAt(column, row + 1)] : undefined)
    const made = this.scene.add.image(at(column), at(row), key) as unknown as PieceOnMap
    made.setName(name).setDepth(name === 'hero' ? 3 : piece.solid ? 1 : like === 'goal' ? 0 : 2)
    made.piece = piece
    this.on.push(made)
    if (walks(name, like, look)) this.walking.add(made, name, like, look)
    if (this.kind === 'puzzle') return made
    if (piece.solid) this.walls.add(made)
    else {
      this.movers.add(made)
      const stands = this.kind === 'jump' && !HANGS.has(like)
      // seen from above nobody should get caught at a corner
      const [wide, high] = (piece.size ?? [28, 28]).map((n) => (this.kind === 'above' ? Math.min(n, 20) : n)) as [number, number]
      const body = made.body!
      body.setSize(wide, high, false).setOffset((SQUARE - wide) / 2, stands ? SQUARE - high : (SQUARE - high) / 2)
      body.setAllowGravity(this.kind === 'jump' && (name === 'hero' || like === 'enemy'))
      body.setMaxVelocity(900, 900)
    }
    return made
  }

  remove(p: PieceOnMap) {
    if (!this.on.includes(p)) return
    if (this.state === 'play') this.noises.gone(p.name, p.piece)
    this.on = this.on.filter((o) => o !== p)
    p.destroy()
  }

  /** Something bad met the hero: a life less, and back to the start of the level. */
  hurt() {
    if (this.state !== 'play' || this.scene.time.now < this.safeUntil) return
    if (--this.lives <= 0) return this.lose()
    this.noises.make('hurt')
    this.safeUntil = this.scene.time.now + SAFE
    this.scene.cameras.main.shake(120, 0.008)
    this.mover.back(this.from)
    this.scene.tweens.add({ targets: this.hero, alpha: 0.25, duration: 100, yoyo: true, repeat: SAFE / 200 - 1, onComplete: () => this.hero.setAlpha(1) })
  }

  /** Throws the hero up, as strong as a jump or as many times that. */
  bounce(times = 1) {
    if (this.mover instanceof Walker) this.mover.bounce(times)
  }

  next() {
    if (this.state !== 'play') return
    if (this.level + 1 >= this.levels.length) return this.win()
    this.noises.make('door')
    this.open(this.level + 1)
    this.say(`${this.words.level} ${this.level + 1}`, 1.5)
  }
  win() {
    this.end(this.words.won, 'win')
  }
  lose() {
    this.end(this.words.lost, 'lose')
  }

  /** Why the door doesn't open yet, in words for the player. Empty when it does. */
  whyClosed(): string {
    if (this.boxesMissing()) return this.words.needsBoxes
    if (this.all('key').length) return this.words.needsKey
    if (this.told.needCoins && this.all('coin').length) return this.words.needsCoins
    return ''
  }

  squareAt = (x: number, y: number) => ({ column: Math.floor(x / SQUARE), row: Math.floor(y / SQUARE) })
  solidAt = (column: number, row: number) => this.solid.has(`${column},${row}`)

  // ---- how it runs ----

  /** From the title, or after the end: everything from the beginning. */
  begin() {
    if (this.state === 'play') return
    this.score = 0
    this.lives = this.numbers.lives ?? 3
    this.state = 'play'
    this.screen.uncover()
    this.noises.make('start')
    this.noises.play()
    this.open(0)
  }

  /** The level again, as it was at its start. */
  again() {
    if (this.state === 'play') this.open(this.level)
  }

  private open(level: number) {
    this.level = level
    this.keys.forget()
    this.scene.scene.restart()
  }

  private end(words: string, noise: string) {
    if (this.state === 'over') return
    this.state = 'over'
    this.noises.quiet()
    this.noises.make(noise)
    let best = this.score
    try {
      best = Math.max(best, Number(localStorage.getItem(BEST) ?? 0))
      localStorage.setItem(BEST, String(best))
    } catch {
      // then there is no best one
    }
    if (this.kind !== 'puzzle') this.scene.physics.pause()
    this.screen.cover(words, this.score ? [`${this.words.score} ${this.score}`, `${this.words.best} ${best}`] : [], '', this.words.again, () => this.begin())
  }

  /** Builds the level. Phaser calls it each time the scene starts. */
  create(scene: Phaser.Scene) {
    this.scene = scene
    this.on = []
    this.walking = new Steps()
    this.solid.clear()
    this.steps = 0
    this.safeUntil = 0
    const level = this.levels[this.level]!
    const [wide, high] = [level.wide * SQUARE, level.high * SQUARE]
    const [seenWide, seenHigh] = [scene.scale.width, scene.scale.height]
    // nobody has to draw the sky
    const sky = this.kind === 'jump' ? Math.max(0, seenHigh - high) : 0
    const camera = scene.cameras.main
    const back = inStyle(this.told.looks?.back ?? BACKS[this.kind], this.told.looks)
    if (isSprite(back)) scene.add.tileSprite(0, -sky, wide, high + sky, drawing(scene, 'back', 'back', back)).setOrigin(0).setDepth(-1)
    camera.setBackgroundColor(isSprite(back) ? '#1a1c2c' : back)
    if (this.kind !== 'puzzle') {
      this.walls = scene.physics.add.staticGroup()
      this.movers = scene.physics.add.group()
      scene.physics.world.setBounds(0, -sky, wide, high + sky, true, true, this.kind === 'above', this.kind === 'above')
    }
    const pieces: [string, number, number][] = []
    level.cells.forEach((row, r) => row.forEach((letter, c) => {
      const name = this.letters[letter]
      if (isEmpty(letter) || !name) return
      if (this.pieces[name]?.solid) this.solid.add(`${c},${r}`)
      pieces.push([name, c, r])
    }))
    for (const [name, c, r] of pieces) {
      const made = this.add(name, c, r)
      if (name === 'hero') this.hero = made
      if (this.solidAt(c, r) && made.body) {
        // two walls side by side are one, so nobody gets caught where they meet
        const faces = (made.body as unknown as Phaser.Physics.Arcade.StaticBody).checkCollision
        Object.assign(faces, { up: !this.solidAt(c, r - 1), down: !this.solidAt(c, r + 1), left: !this.solidAt(c - 1, r), right: !this.solidAt(c + 1, r) })
      }
    }
    this.had = { coin: this.all('coin').length, goal: this.all('goal').length }
    this.from = { x: this.hero.x, y: this.hero.y }
    // a level smaller than the picture is in the middle of it
    camera.setBounds(Math.min(0, (wide - seenWide) / 2), sky ? -sky : Math.min(0, (high - seenHigh) / 2), Math.max(wide, seenWide), Math.max(high, seenHigh))
    camera.startFollow(this.hero, true, 0.15, 0.15)
    this.mover = this.kind === 'puzzle' ? new Pusher(this) : new Walker(this)
    if (this.kind !== 'puzzle') {
      this.hero.body!.setCollideWorldBounds(true)
      this.all('enemy').concat(this.on.filter((p) => p.piece.is === 'enemy')).forEach((p) => p.body?.setCollideWorldBounds(true))
      scene.physics.add.collider(this.movers, this.walls)
      if (this.state !== 'play') scene.physics.pause()
    }
    if (this.state === 'play') this.told.start?.(this)
  }

  update(seconds: number) {
    if (this.state === 'play') {
      this.mover.move(seconds)
      this.told.every?.(this, seconds)
      for (const p of [...this.on]) if (this.on.includes(p) && this.state === 'play') p.piece.every?.(this, p, seconds)
      if (this.kind !== 'puzzle') this.meet()
      if (this.finished()) this.next()
    }
    this.walking.update(seconds)
    for (const door of this.all('door')) door.setAlpha(this.whyClosed() ? 0.45 : 1)
    this.count()
    this.keys.seen()
  }

  /** Whoever is on somebody else now. */
  private meet() {
    const touch = (a: PieceOnMap, b: PieceOnMap) => {
      const [x, y] = [a.body!, b.body!]
      return x.right > y.left && y.right > x.left && x.bottom > y.top && y.bottom > x.top
    }
    for (const p of [...this.on]) {
      if (p === this.hero || !p.active || this.state !== 'play') continue
      if (p.piece.touch && (p.piece.solid ? this.mover.leansOn(p) : touch(p, this.hero))) this.touched(p)
      for (const [name, then] of Object.entries(p.piece.meets ?? {})) {
        for (const other of name === 'wall' ? this.on.filter((o) => o.piece.solid) : this.all(name)) if (p.active && other !== p && touch(p, other)) then(this, p, other)
      }
    }
    const level = this.levels[this.level]!
    if (this.kind === 'jump' && this.hero.active && this.hero.y > level.high * SQUARE + SQUARE) this.fell()
  }
  /** The hero is on it. */
  touched(p: PieceOnMap) {
    const { lives } = this
    p.piece.touch?.(this, p)
    // the hero took something of the game's own that nobody gave a sound
    if (!this.on.includes(p) && this.lives >= lives && !this.noises.knows(p.name, p.piece)) this.noises.make('coin')
  }
  private fell() {
    this.safeUntil = 0
    this.hurt()
  }

  private boxesMissing(): boolean {
    const boxes = new Set(this.all('box').map((b) => { const at = this.squareAt(b.x, b.y); return `${at.column},${at.row}` }))
    return this.all('goal').some((g) => { const at = this.squareAt(g.x, g.y); return !boxes.has(`${at.column},${at.row}`) })
  }

  /** A level without a door ends when its boxes are in place, or its coins are taken. */
  private finished(): boolean {
    if (this.state !== 'play' || this.all('door').length || this.mover.busy) return false
    if (this.had.goal) return !this.boxesMissing()
    return !!this.had.coin && !this.all('coin').length
  }

  private count() {
    const w = this.words
    const counts: [string, string | number][] = []
    if (this.kind === 'puzzle') counts.push([w.steps, this.steps])
    if (this.kind !== 'puzzle' || this.score) counts.push([w.score, this.score])
    if (this.kind !== 'puzzle') counts.push([w.lives, this.state === 'title' ? (this.numbers.lives ?? 3) : this.lives])
    if (this.levels.length > 1) counts.push([w.level, `${this.level + 1}/${this.levels.length}`])
    this.screen.show(counts, [
      ...(this.kind === 'puzzle' ? [[w.undo, () => { this.keys.press('z'); this.keys.release('z') }], [w.restart, () => this.again()]] as [string, () => void][] : []),
      ...(this.noises.any ? [[isOn() ? '🔊' : '🔇', () => turn(!isOn()), w.sound] as [string, () => void, string]] : []),
    ])
  }
}

/** All pieces of a game: the ready ones, and its own with what they take from those. */
export function piecesOf(told: Told, letters: Record<string, string>): { pieces: Record<string, Piece>; letters: Record<string, string> } {
  const pieces: Record<string, Piece> = { ...READY }
  const all = { ...letters }
  for (const [letter, own] of Object.entries(told.pieces ?? {})) {
    // a letter that stands for a ready piece changes that one, unless it is given another name
    const name = own.name ?? letters[letter] ?? letter
    const like = own.is ?? (READY[name] ? name : undefined)
    if (like && !READY[like]) throw new Error(`The piece "${name}" is like "${like}", which there isn't. There are: ${Object.keys(READY).join(', ')}.`)
    pieces[name] = { ...(like ? READY[like] : {}), ...own, ...(like && { is: like }) }
    if (letter.length <= 2) all[letter] = name
  }
  return { pieces, letters: all }
}
