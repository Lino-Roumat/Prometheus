// How the pieces look: a ready sprite such as "slime purple", a plain shape in one colour, or a sign such as 🐸.

import type {} from 'phaser'
import { meant, sprite } from '../sprites'
import { GROUPS, signOf } from '../sprites/set'

/** How wide and high a square of a level is. */
export const SQUARE = 32

export const LOOKS: Record<string, string> = {
  wall: '#5c4a3d', hero: '#e8590c', enemy: '#7048e8', coin: '#fab005', door: '#2b8a3e', spike: '#495057', key: '#f59f00', box: '#c58b4e', goal: '#e03131',
  spring: '#0ca678', heart: '#e03131',
}
export const BACKS = { jump: '#a5d8ff', above: '#d8f0c4', puzzle: '#efe6d2' }

type Draw = (c: CanvasRenderingContext2D, colour: string) => void
const eyes: Draw = (c) => {
  c.fillStyle = '#fff'
  c.fillRect(9, 9, 6, 8)
  c.fillRect(19, 9, 6, 8)
  c.fillStyle = '#212529'
  c.fillRect(12, 12, 3, 4)
  c.fillRect(22, 12, 3, 4)
}
/** With light from above. Where another one goes on above or below, there is no edge. */
const box = (x: number, y: number, wide: number, high: number, above = false, below = false): Draw => (c, colour) => {
  c.fillStyle = colour
  c.fillRect(x, y, wide, high)
  c.fillStyle = 'rgba(255,255,255,.22)'
  if (!above) c.fillRect(x, y, wide, 3)
  c.fillStyle = 'rgba(0,0,0,.2)'
  if (!below) c.fillRect(x, y + high - 3, wide, 3)
}
const shape = (points: [number, number][]): Draw => (c, colour) => {
  c.fillStyle = colour
  c.beginPath()
  points.forEach(([x, y]) => c.lineTo(x, y))
  c.fill()
}
const ring = (x: number, y: number, r: number, line: number): Draw => (c, colour) => {
  c.strokeStyle = colour
  c.lineWidth = line
  c.beginPath()
  c.arc(x, y, r, 0, 7)
  c.stroke()
}
const all = (...draws: Draw[]): Draw => (c, colour) => draws.forEach((d) => d(c, colour))

const SHAPES: Record<string, Draw> = {
  hero: all(box(4, 4, 24, 28), eyes),
  enemy: all(box(3, 6, 26, 26), eyes, (c, colour) => { c.fillStyle = colour; c.fillRect(8, 8, 18, 3) }),
  coin: all(ring(16, 16, 5, 10), (c) => { c.fillStyle = 'rgba(255,255,255,.55)'; c.fillRect(12, 10, 3, 8) }),
  door: all(box(4, 0, 24, 32), (c) => { c.fillStyle = '#fff'; c.fillRect(21, 15, 4, 4) }),
  spike: shape([[0, 32], [8, 10], [16, 32], [24, 10], [32, 32]]),
  key: all(ring(10, 16, 5, 4), box(15, 14, 14, 4), box(23, 18, 4, 6)),
  box: all(box(2, 2, 28, 28), (c) => { c.strokeStyle = 'rgba(0,0,0,.28)'; c.lineWidth = 3; c.strokeRect(7, 7, 18, 18) }),
  goal: all(ring(16, 16, 8, 3), ring(16, 16, 2, 4)),
  spring: all(box(2, 24, 28, 8), box(8, 18, 16, 6)),
  heart: shape([[16, 28], [4, 15], [4, 8], [10, 5], [16, 11], [22, 5], [28, 8], [28, 15]]),
}

const isColour = (look: string) => CSS.supports('color', look)
export const isSprite = (look: string) => !isColour(look) && meant(look) !== null
/** In a game with ready pictures, a sign that shows the same as one of them becomes that picture, so that all of it has
 *  one style. Asked for dragons, a small model wrote 🐉 between a knight and a wall. */
export const inStyle = (look: string, looks: Record<string, string> = {}) => (Object.values(looks).some((l) => isSprite(String(l))) ? (signOf(look) ?? look) : look)

/** It walks in four pictures: the hero, whoever is like an enemy, and any other living thing. */
export function walks(name: string, like: string, look: string): boolean {
  if (!isSprite(look)) return false
  const { name: is } = meant(look)!.sprite
  return name === 'hero' || like === 'enemy' || [...GROUPS.heroes, ...GROUPS.monsters].some((s) => s.name === is)
}

/** Draws a piece once. Everything that looks like it uses the same drawing. `next` says for a wall whether another one is
 *  right above it and right below. `step` is one of the four pictures of walking. */
export function drawing(scene: Phaser.Scene, name: string, like: string, look: string, next?: [above: boolean, below: boolean], step = 0): string {
  const key = `${name} ${look} ${next ?? ''} ${step}`
  if (scene.textures.exists(key)) return key
  const made = scene.textures.createCanvas(key, SQUARE, SQUARE)!
  const c = made.getContext()
  if (isSprite(look)) {
    c.imageSmoothingEnabled = false
    c.drawImage(sprite.walk(look)[step]!, 0, 0, SQUARE, SQUARE)
  } else if (isColour(look)) (next ? box(0, 0, 32, 32, ...next) : (SHAPES[like] ?? box(1, 1, 30, 30)))(c, look)
  else {
    c.font = '26px "Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji", sans-serif'
    c.textAlign = 'center'
    c.textBaseline = 'middle'
    c.fillStyle = '#212529'
    c.fillText(look, 16, 18, SQUARE)
  }
  made.refresh()
  return key
}
