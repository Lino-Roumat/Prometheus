import { byName } from '../projects/state'
import { useApp } from '../store'
import { text } from '../text'
import type { DateFilter, Filters, Kind } from './workspace'

const t = text.search

export function SearchFilters({ value, change }: { value: Filters; change: (next: Filters) => void }) {
  const projects = useApp((s) => s.projects)
  const choose = (part: Partial<Filters>) => change({ ...value, ...part })
  return (
    <div className="search-filters">
      <select aria-label={t.type} value={value.kind} onChange={(e) => choose({ kind: e.target.value as Kind })}>
        {Object.entries(t.kinds).map(([id, name]) => <option key={id} value={id}>{name}</option>)}
      </select>
      <select aria-label={t.project} value={value.project} onChange={(e) => choose({ project: e.target.value })}>
        <option value="">{t.projects}</option>
        {[...projects].sort(byName).map((p) => <option key={p.id} value={p.id}>{p.name}{p.archived && ' · ' + text.archive.is}</option>)}
      </select>
      <select aria-label={t.date} value={value.date} onChange={(e) => choose({ date: e.target.value as DateFilter })}>
        {Object.entries(t.dates).map(([id, name]) => <option key={id} value={id}>{name}</option>)}
      </select>
      {value.date === 'range' && <div>
        <label>{t.from}<input type="date" value={value.from} max={value.to} onChange={(e) => choose({ from: e.target.value })} /></label>
        <label>{t.to}<input type="date" value={value.to} min={value.from} onChange={(e) => choose({ to: e.target.value })} /></label>
      </div>}
    </div>
  )
}
