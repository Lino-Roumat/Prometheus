// The ready sprites. Each begins with its name and its usual colour. Then come 16 rows, where each letter is a pixel.
// A row of 8 letters is the left half, and the right half is its mirror.

import ground from './ground'
import heroes from './heroes'
import monsters from './monsters'
import things from './things'

export const SIZE = 16

export interface Sprite {
  name: string
  colour: string
  /** Rows of 16 letters. */
  rows: string[]
  /** Colours for letters of its own. */
  own?: Record<string, string>
}

export const mirrored = (row: string) => (row.length === SIZE / 2 ? row + [...row].reverse().join('') : row)

function read(words: string): Sprite[] {
  return words.trim().split('\n\n').map((part) => {
    const [head = '', ...rows] = part.split('\n')
    const [name = '', colour = ''] = head.split(' ')
    return { name, colour, rows: rows.map(mirrored) }
  })
}

export const GROUPS = { heroes: read(heroes), monsters: read(monsters), things: read(things), ground: read(ground) }
export const SPRITES = new Map(Object.values(GROUPS).flat().map((s) => [s.name, s]))

/** What models call them as well. */
const SAME: Record<string, string> = {
  wizard: 'mage', witch: 'mage', warrior: 'knight', fighter: 'knight', soldier: 'knight', hero: 'knight', player: 'knight', thief: 'rogue', ninja: 'rogue', assassin: 'rogue',
  ranger: 'archer', hunter: 'archer', elf: 'archer', barbarian: 'viking', dwarf: 'viking', queen: 'princess', man: 'villager', merchant: 'villager',
  monster: 'slime', blob: 'slime', enemy: 'slime', enemie: 'slime', foe: 'slime', bones: 'skeleton', spirit: 'ghost', orc: 'goblin', troll: 'goblin', demon: 'devil', imp: 'devil', boss: 'dragon', mouse: 'rat', worm: 'snake',
  gold: 'coin', money: 'coin', diamond: 'gem', crystal: 'gem', ruby: 'gem', jewel: 'gem', treasure: 'chest', bottle: 'potion', life: 'heart', dagger: 'sword', blade: 'sword',
  wand: 'staff', food: 'meat', chicken: 'meat', fire: 'torch', paper: 'scroll', map: 'scroll', armor: 'shield', armour: 'shield',
  brick: 'wall', bricks: 'wall', tile: 'floor', ground: 'floor', stone: 'rock', boulder: 'rock', bush: 'tree', gate: 'door', ladder: 'stairs', exit: 'stairs', spike: 'spikes', trap: 'spikes', box: 'crate',
}

/** The signs that show the same thing. */
const SIGNS: Record<string, string> = {
  '🧙': 'mage', '🥷': 'rogue', '🏹': 'bow', '🤴': 'king', '👑': 'king', '👸': 'princess', '🧝': 'archer', '🛡': 'shield', '⚔': 'sword', '🗡': 'sword', '🪓': 'axe',
  '💀': 'skeleton', '☠': 'skeleton', '🦇': 'bat', '👻': 'ghost', '👺': 'goblin', '👹': 'goblin', '🕷': 'spider', '🧟': 'zombie', '👁': 'eye', '👿': 'devil', '😈': 'devil', '🗿': 'golem',
  '🐀': 'rat', '🐁': 'rat', '🐍': 'snake', '🐉': 'dragon', '🐲': 'dragon', '🧪': 'potion', '💰': 'coin', '🪙': 'coin', '❤': 'heart', '💎': 'gem', '💍': 'ring', '💣': 'bomb',
  '🔑': 'key', '🗝': 'key', '🪄': 'staff', '📜': 'scroll', '🍖': 'meat', '🍗': 'meat', '🔥': 'torch', '🧱': 'wall', '🌊': 'water', '🌲': 'tree', '🌳': 'tree', '🪨': 'rock', '🚪': 'door', '📦': 'crate', '🛢': 'barrel',
}
/** The name of the sprite that shows the same as this sign. */
export const signOf = (sign: string): string | undefined => SIGNS[sign.trim().replace(/\ufe0f/g, '')]

/** The one with this name, however it is written. */
export function spriteOf(word: string): Sprite | undefined {
  const said = word.toLowerCase()
  const one = said.replace(/s$/, '')
  return SPRITES.get(said) ?? SPRITES.get(one) ?? SPRITES.get(SAME[said] ?? SAME[one] ?? '')
}
