// Starts a game: Kaplay (https://kaplayjs.com) with the pictures, sounds and helpers of the kit.

import kaplay from 'kaplay'
import { useBackground } from './background.js'
import { controller, touchButtons } from './hands.js'
import { problems } from './check.js'
import { cameraFollows, isSolid, level } from './level.js'
import { bar, burst, flies, floats, message, say, thin, walks } from './parts.js'
import { getReady, getReadyAll, pageWords, sprite, TILE, useLook } from './pictures.js'
import { look, thingAt } from './things.js'
import { getSoundsReady, makeSound, music, player } from './sounds.js'

/** Which buttons a phone needs, from the keys that the page listens to. */
function keysOf(words) {
  const keys = [...words.matchAll(/(?:onKey\w*|isKey\w*)\(\s*(\[[^\]]*\]|['"][^'"]*['"])/g)].flatMap(([, k]) => [...k.matchAll(/['"]([^'"]+)['"]/g)].map(([, name]) => name))
  const down = keys.includes('down')
  return { up: down && keys.includes('up'), down, buttons: [['space', 'Space'], ['x', 'KeyX'], ['z', 'KeyZ'], ['e', 'KeyE']].filter(([name]) => keys.includes(name)).map(([, code]) => code) }
}

/** Wide enough for fifteen tiles, and always the same part of the game on every screen. */
const SIZE = [960, 540]

/** Kaplay only draws a mistake on the game and writes it down, where nobody reads it. */
function tellMistakes() {
  const write = console.error
  console.error = (...words) => {
    write(...words)
    if (words[0] instanceof Error) setTimeout(() => { throw words[0] })
  }
}

export function startGame(options = {}) {
  tellMistakes()
  const { look: style = 'cartoon', background = null, gravity = 0, width = SIZE[0], height = SIZE[1], ...more } = options
  document.documentElement.style.cssText += ';height:100%;background:#101220'
  document.body.style.cssText += ';margin:0;height:100%;overflow:hidden'
  const plain = Array.isArray(background) || /^#/.test(background ?? '')
  const k = kaplay({
    width, height, stretch: true, letterbox: true, texFilter: 'linear', touchToMouse: true, global: true,
    // it must not take the keyboard away from what the person is writing beside it
    focus: false,
    background: plain ? background : '#101220', pixelDensity: Math.min(2, window.devicePixelRatio || 1), ...more,
  })
  useLook(style, k.loadSprite, k.sprite)
  Object.assign(window, { sprite, play: player(k.play), level, cameraFollows, isSolid, walks, flies, floats, thin, bar, message, say, burst, music, makeSound, TILE, look, startGame })
  window.background = (name) => useBackground(name)
  k.setGravity(gravity)
  addEventListener('focus', () => k.canvas.focus())
  // in a window of its own it has the keyboard from the start
  if (document.hasFocus()) k.canvas.focus()
  const hear = () => (controller(), requestAnimationFrame(hear))
  hear()
  touchButtons(keysOf(pageWords()))
  if (window.__prometheus) Object.assign(__prometheus, { thingAt, problems })
  getReadyAll()
  getReady('heart')
  getSoundsReady()
  if (background && !plain) window.background(background)
  return k
}
