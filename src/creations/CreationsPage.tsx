import { useState } from 'react'
import { ToArchive } from '../archive/ArchivePage'
import { titleOf } from '../panel/Card'
import type { Kind } from '../panel/find'
import { NewGame } from '../games/NewGame'
import { goTo } from '../store'
import { text } from '../text'
import { Nano } from '../ui/Nano'
import { Button, FindBox, Pick } from '../ui/parts'
import { Cell } from './Cell'
import { useCreations } from './state'
import './creations.css'

const t = text.creations
type Group = 'all' | Kind
const GROUPS: Kind[] = ['web', 'diagram', 'document', 'code']

export function CreationsPage() {
  const { all, archived, looking, mark } = useCreations()
  const [words, setWords] = useState('')
  const [group, setGroup] = useState<Group>('all')
  const [limit, setLimit] = useState(36)
  const [game, setGame] = useState(false)
  const wanted = words.trim().toLowerCase()
  const there = GROUPS.filter((g) => all.some((c) => c.item.kind === g))
  const at = group === 'all' || there.includes(group) ? group : 'all'
  const shown = all.filter((c) => (at === 'all' || c.item.kind === at) && titleOf(c.item).toLowerCase().includes(wanted))
  return (
    <div className="projects creations">
      <header>
        <h1 data-tour="creations">{t.title}</h1>
        {all.length > 0 && <FindBox label={t.find} value={words} onChange={value => { setWords(value); setLimit(36) }} />}
        {there.length > 1 && <Pick<Group> label={t.which} value={at} options={[['all', t.all], ...there.map((g): [Group, string] => [g, t.groups[g]])]} onPick={value => { setGroup(value); setLimit(36) }} />}
        <Button onClick={() => setGame(true)}>{text.games.make}</Button>
      </header>
      <ul>
        {shown.slice(0, limit).map((c) => <Cell key={c.item.id} c={c} onMark={(change) => mark(c.item.id, change)} />)}
      </ul>
      {shown.length > limit && <Button onClick={() => setLimit(limit + 36)}>{t.moreCrafts}</Button>}
      {!all.length && (
        <div className="creations-empty">
          <Nano mood={looking ? 'run' : 'idle'} size={78} place="local" />
          {looking ? <p className="muted">{t.looking}</p> : <><h2>{t.empty}</h2><p className="muted">{t.emptyAbout}</p><Button kind="main" onClick={() => goTo('home')}>{t.start}</Button></>}
        </div>
      )}
      {all.length > 0 && !shown.length && <p className="muted none">{t.none}</p>}
      {game && <NewGame onClose={() => setGame(false)} />}
      {archived.length > 0 && <ToArchive count={archived.length} />}
    </div>
  )
}
