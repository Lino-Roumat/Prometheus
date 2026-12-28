// How the hero moves in a game seen from the side, and in one seen from above.

import type { Game, PieceOnMap } from './game'

/** A jump still counts this long after the edge, and this long before the ground, in seconds. Nobody notices, but
 *  without it every game feels as if it didn't listen. */
const LATE = 0.1
const EARLY = 0.12

export class Walker {
  readonly busy = false
  private sinceGround = 9
  private sinceWish = 9
  /** Going up from a jump, which ends sooner when the key is let go. */
  private rising = false

  constructor(private game: Game) {
    // a level may begin while the hero is asked to jump
    this.sinceWish = 9
  }

  back(to: { x: number; y: number }) {
    this.game.hero.body!.reset(to.x, to.y)
    this.rising = false
  }

  bounce(times: number) {
    this.rising = false
    this.game.hero.body!.setVelocityY(-(this.game.numbers.jump ?? 500) * times)
  }

  move(seconds: number) {
    const { hero, key, tapped, numbers, kind } = this.game
    const body = hero.body!
    const across = Number(key('right')) - Number(key('left'))
    const speed = numbers.speed!
    if (across) hero.setFlipX(across < 0)
    if (kind === 'above') {
      const down = Number(key('down')) - Number(key('up'))
      const both = across && down ? Math.SQRT1_2 : 1
      return void body.setVelocity(across * speed * both, down * speed * both)
    }
    // quick, but not at once
    const toward = across * speed
    const much = speed * seconds * 12
    body.setVelocityX(Math.abs(toward - body.velocity.x) <= much ? toward : body.velocity.x + Math.sign(toward - body.velocity.x) * much)

    this.game.scene.physics.world.gravity.y = numbers.gravity!
    this.sinceGround = body.blocked.down ? 0 : this.sinceGround + seconds
    this.sinceWish = tapped('jump') ? 0 : this.sinceWish + seconds
    if (this.sinceWish < EARLY && this.sinceGround < LATE) {
      body.setVelocityY(-numbers.jump!)
      this.game.noises.make('jump')
      this.sinceWish = this.sinceGround = 9
      this.rising = true
    }
    if (body.velocity.y >= 0) this.rising = false
    if (this.rising && !key('jump')) {
      body.setVelocityY(body.velocity.y * 0.45)
      this.rising = false
    }
  }

  /** The hero stands on it or is held back by it. */
  leansOn(p: PieceOnMap): boolean {
    const [a, b] = [this.game.hero.body!, p.body!]
    return a.right > b.left - 2 && a.left < b.right + 2 && a.bottom > b.top - 2 && a.top < b.bottom + 2
  }
}
