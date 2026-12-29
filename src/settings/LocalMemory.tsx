import { lookForModels, saveSetting, useApp } from '../store'
import { text } from '../text'
import type { Settings } from '../types'
import { Pick } from '../ui/parts'
import { Row } from './SettingsPage'

const t = text.settings
type LocalMemory = NonNullable<Settings['localMemory']>

/** About how many pages each size holds, see core/src/models/size.rs. */
const PAGES: Record<LocalMemory, number> = { normal: 40, large: 80, largest: 160 }
/** 16,384 tokens are about 40 pages. */
const pages = (tokens: number) => Math.round(tokens / 4096) * 10

/** How much of a chat the models in Ollama and LM Studio hold. The next answer loads the model with the new size. */
function Choice() {
  const size = useApp((s) => s.settings.localMemory) ?? 'normal'
  const pick = async (localMemory: LocalMemory) => {
    await saveSetting({ localMemory })
    await lookForModels()
  }
  return (
    <Row name={t.localMemory} about={t.localMemoryAbout(PAGES[size])} tour="local-memory">
      <Pick label={t.localMemory} value={size} options={Object.entries(t.localMemorySizes) as [LocalMemory, string][]} onPick={(v) => void pick(v)} />
    </Row>
  )
}

/** Strata can't be told a size from here, so this shows what its models hold and where to change it. */
export function LocalMemorySize() {
  const sources = useApp((s) => s.sources) ?? []
  const aliases = useApp((s) => s.settings.aliases)
  const strata = sources.find((s) => s.id === 'strata')
  const choice = !strata || sources.some((s) => s.id === 'ollama' || s.id === 'lmstudio')
  const sizes = strata?.models.flatMap((m) => (m.memory ? [t.strataHolds(aliases?.[m.key] || m.name, pages(m.memory), m.memory)] : [])) ?? []
  return (
    <>
      {choice && <Choice />}
      {strata && <Row name={t.strataMemory} about={[...sizes, t.strataMemoryAbout].join(' ')} tour={choice ? undefined : 'local-memory'} />}
    </>
  )
}
