import { expect, test } from 'vitest'
import { isGame } from './game'

test('what plays gets the buttons of a game', () => {
  const is = (html: string, marks = '') => isGame({ html, marks })
  expect(is('', '<script library="game-kit"></script>')).toBe(true)
  expect(is('<canvas id=c></canvas><script>addEventListener("keydown", go); requestAnimationFrame(draw)</script>')).toBe(true)
  expect(is('<script>const c = document.createElement("canvas"); c.onpointerdown = go; setInterval(draw, 16)</script>')).toBe(true)
  // a chart is drawn once, and a clock hears nothing
  expect(is('<canvas id="chart"></canvas><script>new Chart(c, {})</script>')).toBe(false)
  expect(is('<canvas id=clock></canvas><script>setInterval(draw, 1000)</script>')).toBe(false)
})
