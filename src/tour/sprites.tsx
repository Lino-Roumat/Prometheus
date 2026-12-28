import { useMemo, useState } from 'react'
import { SPRITES } from '../../libraries/sprites/set'
import { Pixels, Walking } from '../games/Canvas'
import { drawn } from '../games/pixels'
import '../games/sprites.css'

const WHO = ['knight', 'mage', 'princess', 'slime', 'skeleton', 'bat', 'dragon', 'chest', 'potion', 'coin', 'key', 'sword']

/** Some of the ready ones, on their way. */
export const Figures = () => <div className="tour-figures">{WHO.map((name) => <span key={name}><Walking drawing={SPRITES.get(name)!} /></span>)}</div>

/** A small piece of the sprite maker that works: whoever clicks on it draws. */
export function Drawn() {
  const slime = useMemo(() => SPRITES.get('slime')!, [])
  const [rows, setRows] = useState(slime.rows)
  const drawing = { ...slime, colour: 'purple', rows }
  return (
    <div className="tour-draws">
      <Pixels drawing={drawing} onDraw={(from, to) => setRows((r) => drawn(r, from, to, '2', true))} />
      <span><Walking drawing={drawing} /></span>
    </div>
  )
}
