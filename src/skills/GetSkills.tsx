import { useEffect, useRef, useState } from 'react'
import { base64 } from '../chat/files'
import { asProblem, call } from '../host'
import { attempt, useApp } from '../store'
import { explain, text } from '../text'
import type { Problem } from '../types'
import { Icon } from '../ui/Icon'
import { Ask, Button, Dialog, FindBox, IconButton } from '../ui/parts'
import { Alarms, Contents, Labels } from './Reading'
import { placeOf } from './SkillDialog'
import { iconOf, lookFor, ready, take, together, use } from './state'
import type { Found, Inside, Shelf, Skill } from './types'

const t = text.skills.shelf
/** Of a file, like for those in the message box. */
const LIMIT = 20 * 1024 * 1024

/** All of one skill, before the person has it. The button stands under what there is to read. */
function Reading({ shelf, n, mine, onRead, onTake }: { shelf: Shelf; n: number; mine: (f: Found) => boolean; onRead: (n: number) => void; onTake: (all: number[]) => void }) {
  const f = shelf.skills[n]!
  const [inside, setInside] = useState<Inside | null>(null)
  const all = together(shelf.skills, n)
  useEffect(() => {
    let here = true
    setInside(null)
    void attempt(call<Inside>('found_skill', { look: shelf.look, n })).then((i) => here && setInside(i))
    return () => void (here = false)
  }, [shelf.look, n])
  return (
    <>
      <header className="skill-head">
        <span className="tile plain"><Icon name={iconOf(f)} /></span>
        <div><h2>/{f.name}</h2><p className="muted">{f.maker ? text.skills.one.by(f.maker) : shelf.from && placeOf(shelf.from)}</p></div>
      </header>
      {f.about && <p>{f.about}</p>}
      <Labels needs={f.needs} notes={f.notes} tokens={f.tokens} alone={f.alone} />
      <Alarms all={f.alarms} />
      {inside && (
        <Contents inside={inside}>
          {!mine(f) && all.length > 1 && (
            <section className="skill-more">
              <p>{t.needs}</p>
              {all.slice(1).map((o) => <button key={o} type="button" className="quiet" onClick={() => onRead(o)}><Icon name="cap" size={16} />/{shelf.skills[o]!.name}</button>)}
            </section>
          )}
          {!mine(f) && f.taken && <p className="muted">{t.taken(f.name)}</p>}
          <div className="actions">
            {mine(f) ? <span className="muted">{t.have}</span> : <Button kind="main" onClick={() => onTake(all)}>{all.length > 1 ? t.getMore(all.length) : t.getThis}</Button>}
          </div>
        </Contents>
      )}
    </>
  )
}

/** The list in Prometheus, or what is behind a link or in a file. */
function List({ shelf, mine, onRead, onTake }: { shelf: Shelf; mine: (f: Found) => boolean; onRead: (n: number) => void; onTake: (all: number[]) => void }) {
  const [words, setWords] = useState('')
  const own = shelf.from?.is === 'ready'
  const wanted = words.trim().toLowerCase()
  const row = (f: Found, n: number) => (
    <li key={n}>
      <button type="button" className="found" aria-label={`/${f.name}`} onClick={() => onRead(n)}>
        <span className="tile plain"><Icon name={iconOf(f)} /></span>
        <span><b>/{f.name}</b><small>{f.about}</small>{f.alarms.length > 0 && <small className="warned">{t.alarms(f.alarms.length)}</small>}</span>
      </button>
      {mine(f) ? <small className="muted">{t.have}</small> : own ? <Button aria-label={`${t.get} /${f.name}`} onClick={() => onTake([n])}>{t.get}</Button> : <Button aria-label={`${t.read} /${f.name}`} onClick={() => onRead(n)}>{t.read}</Button>}
    </li>
  )
  const shown = shelf.skills.map((f, n) => ({ f, n })).filter(({ f }) => `${f.name} ${f.about}`.toLowerCase().includes(wanted))
  return (
    <>
      {shelf.skills.length > 20 && <FindBox label={text.skills.find} value={words} onChange={setWords} />}
      <ul className="found-list">{shown.map(({ f, n }) => row(f, n))}</ul>
      {!shown.length && <p className="muted">{text.skills.none}</p>}
    </>
  )
}

function Got({ all, onMore }: { all: Skill[]; onMore: () => void }) {
  return (
    <>
      <h2 role="status">{t.got(all.map((s) => s.name))}</h2>
      <p className="muted">{t.gotAbout(all[0]!.name)}</p>
      <div className="actions"><Button onClick={onMore}>{t.more}</Button><Button kind="main" onClick={() => use(all[0]!.name)}>{text.skills.menu.use}</Button></div>
    </>
  )
}

export function GetSkills({ onClose }: { onClose: () => void }) {
  const skills = useApp((s) => s.skills)
  const [shelf, setShelf] = useState<Shelf | null>(null)
  const [at, setAt] = useState<number | null>(null)
  const [got, setGot] = useState<Skill[] | null>(null)
  const [link, setLink] = useState('')
  const [looking, setLooking] = useState(false)
  const [problem, setProblem] = useState<Problem | null>(null)
  const [sure, setSure] = useState<number[] | null>(null)
  const picker = useRef<HTMLInputElement>(null)
  // of several lookups, only the last one counts
  const turn = useRef(0)

  const show = async (work: Promise<Shelf>) => {
    const mine = ++turn.current
    setLooking(true)
    setProblem(null)
    const s = await work.catch((e) => (mine === turn.current && setProblem(asProblem(e)), null))
    if (mine !== turn.current) return
    setLooking(false)
    if (!s) return
    setShelf(s)
    setGot(null)
    // a link to one skill leads right to it
    setAt(s.from?.is !== 'ready' && s.skills.filter((f) => !f.also).length === 1 ? 0 : null)
  }
  const list = () => void show(ready())
  useEffect(() => { list(); return () => void turn.current++ }, [])

  const file = async (f: File) => show(f.size > LIMIT ? Promise.reject({ code: 'skill_too_big' }) : base64(f).then((data) => lookFor({ name: f.name, data })))
  const mine = (f: Found) => f.have !== null && skills.some((s) => s.id === f.have)
  const get = async (all: number[]) => {
    const new_ = await take(shelf!.look, all)
    if (!new_) return
    const names = new Map(all.map((n, i) => [n, new_[i]?.id ?? null]))
    setShelf({ ...shelf!, skills: shelf!.skills.map((f, n) => (names.has(n) ? { ...f, have: names.get(n)! } : f)) })
    // in the list one is got after the other
    if (shelf!.from?.is !== 'ready' || at !== null) setGot(new_)
  }
  const other = shelf?.from && shelf.from.is !== 'ready' ? shelf.from : null
  const left = shelf ? shelf.skills.flatMap((f, n) => (mine(f) ? [] : [n])) : []
  const several = !!shelf && shelf.skills.length > 1
  const back = at !== null && several ? () => setAt(null) : other || at !== null ? list : null
  return (
    <Dialog title={t.title} className="skill-dialog" onClose={onClose}>
      <header className="skill-top">
        {back && !got && <IconButton icon="back" label={at !== null && several ? text.phone.back : t.back} onClick={back} />}
        {at === null && !got ? <h2>{other ? placeOf(other) : t.title}</h2> : <span className="space" />}
        <IconButton icon="close" label={text.close} onClick={onClose} />
      </header>
      {got ? <Got all={got} onMore={list} /> : (
        <>
          {at === null && !other && (
            <>
              <p className="muted">{t.about}</p>
              <form className="skill-from" onSubmit={(e) => { e.preventDefault(); if (link.trim()) void show(lookFor({ link })) }}>
                <input type="text" aria-label={t.link} placeholder={t.link} value={link} onChange={(e) => setLink(e.target.value)} />
                <Button type="submit" disabled={!link.trim() || looking}>{t.look}</Button>
                <Button disabled={looking} onClick={() => picker.current!.click()}>{t.file}</Button>
                <input ref={picker} type="file" hidden accept=".md,.zip,.skill,.txt" onChange={(e) => { const f = e.target.files![0]; e.target.value = ''; if (f) void file(f) }} />
              </form>
            </>
          )}
          {problem && <div className="problem" role="alert"><p>{explain(problem).text}</p></div>}
          {looking && <p className="muted trying" role="status"><i className="busy" />{t.looking}</p>}
          {!looking && shelf && at === null && other && <p className="muted">{t.found(shelf.skills.length)}</p>}
          {!looking && shelf && (at === null ? <List shelf={shelf} mine={mine} onRead={setAt} onTake={(all) => void get(all)} /> : <Reading shelf={shelf} n={at} mine={mine} onRead={setAt} onTake={(all) => void get(all)} />)}
          {!looking && at === null && other && left.length > 1 && <div className="actions"><Button onClick={() => setSure(left)}>{t.getAll(left.length)}</Button></div>}
        </>
      )}
      {sure && <Ask title={t.getAllAsk(sure.length)} about={t.getAllAbout} yes={t.getAllYes} onYes={() => void get(sure)} onClose={() => setSure(null)} />}
    </Dialog>
  )
}
