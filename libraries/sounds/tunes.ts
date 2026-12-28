// The ready music. Each goes round without an end. All of it is made for Prometheus.

import type { Tune } from './notes'

const beat = (one: string, times: number) => Array(times).fill(one).join(' | ')
/** Up and down through the notes of a chord, for one bar. */
const roll = (...chords: string[]) => chords.map((c) => { const [a, b, d] = c.split(' '); return `${a} ${b} ${d} ${b} ${a} ${b} ${d} ${b}` }).join(' | ')

export const TUNES = new Map<string, Tune>(Object.entries({
  dungeon: {
    speed: 100,
    lead: 'a4 - - e5 - - d5 c5 | b4 - c5 - a4 - - - | a4 - - f5 - - e5 d5 | e5 - - - g#4 - b4 - | a4 - - e5 - - d5 c5 | d5 - f5 - a5 - - - | g#5 - e5 - d5 - b4 - | a4 - - - . . . .',
    second: roll('a3 c4 e4', 'a3 c4 e4', 'f3 a3 c4', 'e3 g#3 b3', 'a3 c4 e4', 'd3 f3 a3', 'e3 g#3 b3', 'a3 c4 e4'),
    bass: 'a2 - - - a2 - e2 - | a2 - - - a2 - e2 - | f2 - - - f2 - c3 - | e2 - - - e2 - b2 - | a2 - - - a2 - e2 - | d3 - - - d3 - a2 - | e2 - - - e2 - g#2 - | a2 - - - e2 - . .',
    drums: beat('k . h . s . h .', 7) + ' | k . h . s . s h',
  },
  adventure: {
    speed: 138,
    lead: 'e5 - g5 - c6 - g5 - | d5 - g5 - b5 - g5 - | c5 - e5 - a5 - e5 - | f5 - e5 - d5 - c5 - | e5 - g5 - c6 - d6 - | b5 - - g5 - - d5 - | f5 - a5 - g5 - b5 - | c6 - - - - - . .',
    second: '. e4 . g4 . e4 . g4 | . d4 . g4 . d4 . g4 | . c4 . e4 . c4 . e4 | . c4 . f4 . c4 . f4 | . e4 . g4 . e4 . g4 | . d4 . g4 . d4 . g4 | . c4 . f4 . d4 . g4 | . e4 . g4 . e4 . .',
    bass: 'c3 - c3 g2 c3 - g2 - | g2 - g2 d3 g2 - d3 - | a2 - a2 e3 a2 - e3 - | f2 - f2 c3 f2 - c3 - | c3 - c3 g2 c3 - g2 - | g2 - g2 d3 g2 - d3 - | f2 - f2 - g2 - g2 - | c3 - g2 - c3 - . .',
    drums: beat('k . h h s . h .', 7) + ' | k . s . s s h .',
  },
  boss: {
    speed: 168,
    lead: 'e5 - - g5 - - f#5 - | e5 - d5 - b4 - - - | c5 - - e5 - - g5 - | f#5 - - d5 - - a4 - | e5 - - g5 - - b5 - | a5 - g5 - f#5 - e5 - | g5 - - e5 - - c5 - | d#5 - - f#5 - - b5 -',
    second: roll('e4 g4 b4', 'e4 g4 b4', 'c4 e4 g4', 'd4 f#4 a4', 'e4 g4 b4', 'e4 g4 b4', 'c4 e4 g4', 'b3 d#4 f#4'),
    bass: 'e2 e2 e3 e2 e2 e3 e2 e2 | e2 e2 e3 e2 e2 e3 e2 e2 | c2 c2 c3 c2 c2 c3 c2 c2 | d2 d2 d3 d2 d2 d3 d2 d2 | e2 e2 e3 e2 e2 e3 e2 e2 | e2 e2 e3 e2 e2 e3 e2 e2 | c2 c2 c3 c2 c2 c3 c2 c2 | b1 b1 b2 b1 b1 b2 b1 b1',
    drums: beat('k h s h k k s h', 7) + ' | k s s h s s s s',
  },
  village: {
    speed: 92,
    soft: true,
    lead: 'b4 - - - d5 - - - | g4 - - - b4 - a4 - | g4 - - - e4 - g4 - | a4 - - - - - . . | b4 - - - d5 - g5 - | e5 - - - d5 - b4 - | c5 - b4 - a4 - f#4 - | g4 - - - - - . .',
    second: roll('g3 b3 d4', 'e3 g3 b3', 'c3 e3 g3', 'd3 f#3 a3', 'g3 b3 d4', 'e3 g3 b3') + ' | c3 e3 g3 e3 d3 f#3 a3 f#3 | g3 b3 d4 b3 g3 - - -',
    bass: 'g2 - - - - - - - | e2 - - - - - - - | c3 - - - - - - - | d3 - - - - - - - | g2 - - - - - - - | e2 - - - - - - - | c3 - - - d3 - - - | g2 - - - - - . .',
  },
  mystery: {
    speed: 84,
    soft: true,
    lead: 'd5 - - - . . a4 - | c5 - - - b4 - - - | a4 - - - . . f4 - | g4 - - - - - . . | d5 - - - . . f5 - | e5 - - - c5 - - - | b4 - - - g4 - - - | a4 - - - - - . .',
    second: '. . a3 . d4 . f4 . | . . a3 . c4 . e4 . | . . f3 . a3 . d4 . | . . g3 . b3 . d4 . | . . a3 . d4 . f4 . | . . g3 . c4 . e4 . | . . g3 . b3 . d4 . | . . e3 . a3 . c4 .',
    bass: 'd2 - - - - - - - | a2 - - - - - - - | d2 - - - - - - - | g2 - - - - - - - | d2 - - - - - - - | c2 - - - - - - - | g2 - - - - - - - | a2 - - - - - - -',
    drums: 'k . . . . . h . | . . h . . . . .',
  },
  happy: {
    speed: 150,
    lead: 'f5 - a5 c6 - a5 f5 - | e5 - g5 c6 - g5 e5 - | d5 - f5 a5 - f5 d5 - | d5 - f5 a#5 - f5 d5 - | f5 - a5 c6 - a5 f5 - | e5 - g5 c6 - g5 e5 - | d5 - f5 - e5 - g5 - | f5 - - - f5 - . .',
    second: '. a4 . c5 . a4 . c5 | . g4 . c5 . g4 . c5 | . f4 . a4 . f4 . a4 | . f4 . a#4 . f4 . a#4 | . a4 . c5 . a4 . c5 | . g4 . c5 . g4 . c5 | . f4 . a#4 . g4 . c5 | . a4 . c5 . a4 . .',
    bass: 'f2 - c3 - f2 - c3 - | c3 - g2 - c3 - g2 - | d3 - a2 - d3 - a2 - | a#2 - f2 - a#2 - f2 - | f2 - c3 - f2 - c3 - | c3 - g2 - c3 - g2 - | a#2 - - - c3 - - - | f2 - c3 - f2 - . .',
    drums: beat('k . s . k k s .', 7) + ' | k . s . s . . .',
  },
} satisfies Record<string, Tune>))

/** What models and people call them as well. */
export const SAME_TUNE: Record<string, string> = {
  cave: 'dungeon', crypt: 'dungeon', dark: 'dungeon', castle: 'dungeon', battle: 'boss', fight: 'boss', combat: 'boss', action: 'boss', epic: 'boss', overworld: 'adventure', hero: 'adventure', forest: 'adventure', world: 'adventure', main: 'adventure',
  town: 'village', calm: 'village', peaceful: 'village', shop: 'village', home: 'village', title: 'village', menu: 'village', relaxing: 'village', night: 'mystery', spooky: 'mystery', ambient: 'mystery', sad: 'mystery', haunted: 'mystery', space: 'mystery', fun: 'happy', puzzle: 'happy', cheerful: 'happy', cute: 'happy', upbeat: 'happy',
}
