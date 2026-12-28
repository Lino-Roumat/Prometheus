import { expect, test } from 'vitest'
import { colourOf, letters } from '../../libraries/sprites/colours'
import { GROUPS, SPRITES, spriteOf } from '../../libraries/sprites/set'

test('every ready sprite is 16 by 16 pixels, and each letter has a colour', () => {
  const all = Object.values(GROUPS).flat()
  expect(all).toHaveLength(49)
  // no name is there twice
  expect(SPRITES.size).toBe(all.length)
  for (const { name, colour, rows } of all) {
    const known = colourOf(colour)
    expect(known, name).toBeTruthy()
    expect(rows.map((r) => r.length), name).toEqual(Array(16).fill(16))
    const strange = [...new Set(rows.join(''))].filter((l) => l !== '.' && !letters(known!)[l])
    expect(strange, name).toEqual([])
  }
})

test('names and colours are understood the way models write them', () => {
  const named = (word: string) => spriteOf(word)?.name
  expect(['Knight', 'slimes', 'wizard', 'gold', 'spikes', 'boss', 'bricks', 'constructor', ''].map(named)).toEqual(['knight', 'slime', 'mage', 'coin', 'spikes', 'dragon', 'wall', undefined, undefined])
  expect(['Red', 'gray', '#0f8', '#12AB34', 'tomato', 'constructor'].map(colourOf)).toEqual(['#d8404a', '#8b9bb0', '#00ff88', '#12ab34', null, null])
})

test('a colour has a light tone and two shadows', () => {
  const light = (hex: string) => [1, 3, 5].reduce((sum, at) => sum + Number.parseInt(hex.slice(at, at + 2), 16), 0)
  for (const name of ['red', 'green', 'grey', 'white', 'black']) {
    const { 1: one, 2: two, 3: three, 4: four } = letters(colourOf(name)!)
    const tones = [one!, two!, three!, four!].map(light)
    expect(tones, name).toEqual([...tones].sort((a, b) => b - a))
  }
})
