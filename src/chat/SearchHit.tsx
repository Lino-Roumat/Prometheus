import { set } from '../store'
import { text } from '../text'
import type { SearchHit } from '../types'
import { IconButton } from '../ui/parts'

const dismiss = () => set({ hit: undefined })
const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/** Keep the indexed words visible even if the message is folded or rendered as a card. */
function Marked({ hit }: { hit: SearchHit }) {
  const terms = fold(hit.query).match(/[\p{L}\p{N}]+/gu) ?? []
  const prefix = terms.pop()
  const exact = new Set(terms)
  return hit.excerpt.split(/([\p{L}\p{N}\p{M}]+)/u).map((part, i) => {
    const word = fold(part)
    return exact.has(word) || (prefix && word.startsWith(prefix)) ? <mark key={i}>{part}</mark> : part
  })
}

export function Excerpt({ hit }: { hit: SearchHit }) {
  return (
    <div className="search-hit" data-match={hit.messageId}>
      <span><Marked hit={hit} /></span>
      <IconButton icon="close" label={text.close} onClick={dismiss} />
    </div>
  )
}
