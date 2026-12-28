// The pieces every game can use without saying anything about them.

import type { Game, Piece, PieceOnMap } from './game'
import { SQUARE } from './looks'

/** The letters that stand for them in a level. */
export const LETTERS: Record<string, string> = { '#': 'wall', H: 'hero', E: 'enemy', o: 'coin', D: 'door', '^': 'spike', K: 'key', B: 'box', x: 'goal', S: 'spring', '+': 'heart' }

/** An enemy goes on until something is in its way, and in a game seen from above it comes when it sees the hero. */
function walks(game: Game, me: PieceOnMap) {
  const { body } = me
  const { enemySpeed, sight } = game.numbers
  if (!body) return
  me.way ??= { x: -1, y: 0 }
  if (game.kind === 'jump') {
    if (body.blocked.left) me.way.x = 1
    if (body.blocked.right) me.way.x = -1
    const ahead = game.squareAt(me.x + me.way.x * SQUARE * 0.6, me.y)
    if (body.blocked.down && !game.solidAt(ahead.column, ahead.row + 1)) me.way.x *= -1
    body.setVelocityX(me.way.x * enemySpeed!)
  } else {
    const [dx, dy] = [game.hero.x - me.x, game.hero.y - me.y]
    const far = Math.hypot(dx, dy)
    if (far > 1 && far < (sight ?? 0) * SQUARE) return void body.setVelocity((dx / far) * enemySpeed!, (dy / far) * enemySpeed!)
    if (body.blocked.left || body.blocked.right || body.blocked.up || body.blocked.down) {
      const free = [[1, 0], [-1, 0], [0, 1], [0, -1]].filter(([x, y]) => {
        const at = game.squareAt(me.x, me.y)
        return !game.solidAt(at.column + x!, at.row + y!)
      })
      const [x, y] = free[Math.floor(Math.random() * free.length)] ?? [0, 0]
      me.way = { x: x!, y: y! }
    }
    body.setVelocity(me.way.x * enemySpeed!, me.way.y * enemySpeed!)
  }
  if (me.way.x) me.setFlipX(me.way.x < 0)
}

export const READY: Record<string, Piece> = {
  wall: { solid: true },
  hero: { size: [22, 28] },
  enemy: {
    size: [24, 24],
    every: walks,
    touch(game, me) {
      const hero = game.hero.body
      // from above it is the enemy that loses
      if (game.kind === 'jump' && hero && me.body && hero.velocity.y > 0 && hero.bottom < me.body.center.y + 4) {
        game.remove(me)
        game.addScore(me.piece.points ?? 5)
        game.bounce(0.7)
      } else game.hurt()
    },
  },
  coin: { size: [20, 20], touch(game, me) { game.remove(me); game.addScore(me.piece.points ?? 1) } },
  heart: { size: [22, 22], touch(game, me) { game.remove(me); game.addLife() } },
  key: { size: [26, 20], touch(game, me) { game.remove(me) } },
  spike: { size: [20, 16], touch(game) { game.hurt() } },
  spring: { size: [26, 14], touch(game) { if (!game.hero.body || game.hero.body.velocity.y >= 0) { game.bounce(1.5); game.noises.make('spring') } } },
  door: {
    size: [16, 30],
    touch(game) {
      const why = game.whyClosed()
      if (!why) return game.next()
      game.say(why)
      game.noises.closed()
    },
  },
  box: {},
  goal: {},
}
