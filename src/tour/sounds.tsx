import { useState } from 'react'
import { waveOf } from '../../libraries/sounds'
import { play } from '../../libraries/sounds/player'
import { SOUNDS, type Sound } from '../../libraries/sounds/set'
import { another } from '../games/shape'
import { Wave } from '../games/Wave'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Button } from '../ui/parts'
import '../games/sounds.css'

const SOME = ['coin', 'jump', 'laser', 'explosion', 'magic', 'growl', 'chest', 'potion', 'spring', 'level', 'win', 'lose']
const hear = (sound: Sound) => play(String(Math.random()), () => waveOf(sound))

/** Some of the ready ones. A click plays them. */
export const Heard = () => <div className="sound-chips tour-sounds">{SOME.map((name) => <button key={name} type="button" onClick={() => hear(SOUNDS.get(name)!)}><Icon name="play" size={14} />{name}</button>)}</div>

/** A small piece of the sound maker that works. */
export function Another() {
  const [sound, setSound] = useState(SOUNDS.get('laser')!)
  return (
    <div className="tour-wave">
      <button type="button" className="sound-play" aria-label={text.sounds.play} onClick={() => hear(sound)}><Wave sound={sound} /><Icon name="play" size={26} /></button>
      <Button onClick={() => { const next = another(sound); setSound(next); hear(next) }}>{text.sounds.another}</Button>
    </div>
  )
}
