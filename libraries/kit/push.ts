// How the hero moves in a puzzle: one square at a time, and boxes can be pushed. Every step can be taken back.

import type { Game, PieceOnMap } from './game'
import type { Way } from './keys'
import { SQUARE } from './looks'

const WAYS: [Way, number, number][] = [['left', -1, 0], ['right', 1, 0], ['up', 0, -1], ['down', 0, 1]]

export class Pusher {
  busy = false
  /** Pressed while a step was still going on. It comes right after. */
  private then: Way | undefined
  private before: [PieceOnMap, number, number][][] = []

  constructor(private game: Game) {}

  private at = (p: PieceOnMap) => this.game.squareAt(p.x, p.y)
  private on = (column: number, row: number, name?: string) =>
    (name ? this.game.all(name) : Object.keys(this.game.pieces).flatMap((n) => this.game.all(n))).filter((p) => { const a = this.at(p); return a.column === column && a.row === row && p !== this.game.hero })

  private go(moves: [PieceOnMap, number, number][], then: () => void) {
    this.busy = true
    let left = moves.length
    for (const [p, column, row] of moves) {
      this.game.scene.tweens.add({ targets: p, x: (column + 0.5) * SQUARE, y: (row + 0.5) * SQUARE, duration: this.game.numbers.stepTime!, onComplete: () => {
        if (--left) return
        this.busy = false
        then()
      } })
    }
  }

  /** A step that ended badly begins the level again. */
  back() {
    this.game.again()
  }

  move() {
    const { game } = this
    this.then = WAYS.find(([w]) => game.tapped(w))?.[0] ?? this.then
    if (this.busy) return
    if (game.tapped('again')) return game.again()
    if (game.tapped('undo')) {
      const last = this.before.pop()
      if (last) {
        game.steps--
        this.go(last, () => {})
      }
      return
    }
    // a key pressed just now counts more than one that is still held
    const way = WAYS.find(([w]) => w === this.then) ?? WAYS.find(([w]) => game.key(w))
    this.then = undefined
    if (!way) return
    const [, x, y] = way
    const from = this.at(game.hero)
    const [column, row] = [from.column + x, from.row + y]
    const level = game.levels[game.level]!
    const free = (c: number, r: number) => c >= 0 && r >= 0 && c < level.wide && r < level.high && !game.solidAt(c, r) && !this.on(c, r, 'box').length
    if (x) game.hero.setFlipX(x < 0)
    const box = this.on(column, row, 'box')[0]
    if (box ? !free(column + x, row + y) : !free(column, row)) {
      // what is in the way may still say something
      if (!box) this.on(column, row).filter((p) => p.piece.solid).forEach((p) => game.touched(p))
      return
    }
    const moves: [PieceOnMap, number, number][] = [[game.hero, column, row]]
    if (box) moves.push([box, column + x, row + y])
    this.before.push(moves.map(([p]) => { const a = this.at(p); return [p, a.column, a.row] }))
    game.steps++
    game.noises.make(box ? 'box' : 'step')
    this.go(moves, () => {
      if (box && this.on(column + x, row + y, 'goal').length) game.noises.make('goal')
      this.on(column, row).filter((p) => !p.piece.solid).forEach((p) => game.touched(p))
    })
  }

  leansOn = () => false
}
