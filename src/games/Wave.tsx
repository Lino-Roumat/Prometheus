import { useMemo } from 'react'
import { waveOf } from '../../libraries/sounds'
import type { Sound } from '../../libraries/sounds/set'
import { text } from '../text'
import { outline } from './shape'
import './sounds.css'

/** What a sound looks like, from its beginning to its end. */
export function Wave({ sound }: { sound: Sound }) {
  const parts = useMemo(() => outline(waveOf(sound), 90), [sound])
  return (
    <svg className="sound-wave" viewBox="0 0 270 80" role="img" aria-label={text.sounds.wave}>
      {parts.map((p, i) => <rect key={i} x={i * 3} y={40 - Math.max(0.6, p * 38)} width="2" height={Math.max(1.2, p * 76)} rx="1" />)}
    </svg>
  )
}
