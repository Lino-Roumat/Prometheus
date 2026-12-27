import { get } from '../store'
import { text } from '../text'
import { Ask } from '../ui/parts'
import { change } from './state'

const t = text.skills.box

/** Before a skill that a model on this PC wrote goes to an online one. Asked once for each. */
export function StaysAsk({ name, onYes, onClose }: { name: string; onYes: () => void; onClose: () => void }) {
  const yes = async () => {
    const s = get().skills.find((k) => k.name === name)
    if (s && (await change(s.id, { stays: false }))) onYes()
  }
  return <Ask title={t.staysAsk(name)} about={t.staysAbout} yes={t.staysYes} onYes={() => void yes()} onClose={onClose} />
}
