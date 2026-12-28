import { isSprite, sprite } from '../sprites/index.ts'
import { onCanvas } from '../sprites/canvas.ts'

/** `sprite.instead({ '👺': 'goblin' })` */
sprite.instead = onCanvas(isSprite, sprite)
window.sprite = sprite
