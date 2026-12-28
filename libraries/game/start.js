// Starts a game: Kaplay (https://kaplayjs.com) with the pictures, sounds and helpers of the kit.

import kaplay from 'kaplay'
import { useBackground } from './background.js'
import { cameraFollows, isSolid, level } from './level.js'
import { bar, burst, flies, floats, message, say, thin, walks } from './parts.js'
import { getReady, getReadyAll, sprite, TILE, useLook } from './pictures.js'
import { getSoundsReady, makeSound, music, player } from './sounds.js'

/** Wide enough for fifteen tiles, and always the same part of the game on every screen. */
const SIZE = [960, 540]

export function startGame(options = {}) {
  const { look = 'cartoon', background = null, gravity = 0, width = SIZE[0], height = SIZE[1], ...more } = options
  document.documentElement.style.cssText += ';height:100%;background:#101220'
  document.body.style.cssText += ';margin:0;height:100%;overflow:hidden'
  const plain = Array.isArray(background) || /^#/.test(background ?? '')
  const k = kaplay({
    width, height, stretch: true, letterbox: true, texFilter: 'linear', touchToMouse: true, global: true,
    background: plain ? background : '#101220', pixelDensity: Math.min(2, window.devicePixelRatio || 1), ...more,
  })
  // a mistake inside the game would otherwise only be drawn on it
  k.onError((e) => setTimeout(() => { throw e }))
  useLook(look, k.loadSprite, k.sprite)
  Object.assign(window, { sprite, play: player(k.play), level, cameraFollows, isSolid, walks, flies, floats, thin, bar, message, say, burst, music, makeSound, TILE, look })
  window.background = (name) => useBackground(name, look)
  k.setGravity(gravity)
  getReadyAll()
  getReady('heart')
  getSoundsReady()
  if (background && !plain) window.background(background)
  return k
}
