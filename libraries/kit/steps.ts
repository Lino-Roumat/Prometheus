// Moving pictures: whoever walks shows the four pictures of its sprite one after the other.

import type { PieceOnMap } from './game'
import { drawing } from './looks'

/** So far it goes with one picture. A square has 32. */
const STEP = 14
/** Slower than this in a second it stands. Being pushed out of a wall is no walking. */
const STILL = 12

export class Steps {
  private all = new Map<PieceOnMap, { pictures: string[]; x: number; y: number; far: number }>()

  add(p: PieceOnMap, name: string, like: string, look: string) {
    this.all.set(p, { pictures: [0, 1, 2, 3].map((step) => drawing(p.scene, name, like, look, undefined, step)), x: p.x, y: p.y, far: 0 })
  }

  update(seconds: number) {
    for (const [p, was] of this.all) {
      if (!p.active) {
        this.all.delete(p)
        continue
      }
      const far = Math.hypot(p.x - was.x, p.y - was.y)
      // one that was put somewhere else didn't walk there
      was.far = far < STILL * seconds || far > 40 ? 0 : was.far + far
      was.x = p.x
      was.y = p.y
      // the first step is seen at once
      const picture = was.pictures[was.far ? (Math.floor(was.far / STEP) + 1) % 4 : 0]!
      if (p.texture.key !== picture) p.setTexture(picture)
    }
  }
}
