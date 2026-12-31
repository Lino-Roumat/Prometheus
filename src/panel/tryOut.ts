// Opens pages where nobody sees them, presses their buttons and keys, and says what went wrong, because a model can't
// see from reading whether a page works. Max asks for it with the pages of an answer (core/src/chat/max/open.rs), the
// coding agent with a page of its folder (core/src/agent/pages.rs), which it can also play with a script of its own, and
// Prometheus with every game that an answer made (core/src/eyes). Of a game it also takes pictures.

import { useEffect } from 'react'
import { openers } from '../ears'
import { call, shell } from '../host'
import { onPhone } from '../phone/on'
import { text } from '../text'
import type { Made, Message, OpenChat, TryOut, TryPage } from '../types'
import { wait } from '../ui/wait'
import { findItems } from './items'
import { withLibraries } from './libraries'
import { madePages } from './made'
import { wholePage, withKept, type Tried } from './page'

const t = text.tryOut
/** What one answer opens at most, and how many troubles of each are told. */
const PAGES = 3
const TROUBLES = 4
/** Long enough for its first pictures, and for what a button begins. */
const PAUSE = 1200
/** After its beginning a game first shows what it is. */
const BEGUN = 900
/** A page that says nothing for this long is caught in a loop. */
const STUCK = 12_000
/** When only one point of a plan is gone through, the page is as soon ready as for a person who is quick. */
const READY = 500
/** A script of a model may wait for something to happen in a game. */
const PLAYED = 40_000

/** What only fails because nobody really clicked. */
const ONLY_HERE = /user (?:gesture|activation|didn.t interact)|play\(\) failed|pointer ?lock|fullscreen|permissions policy|clipboard/i

interface Found {
  trouble: string[]
  blocked: string[]
  seen: string
  moves: boolean | null
  returned?: string
  broke?: string
  /** What was measured in the pictures of a game, and the pictures. */
  wrong: string[]
  shots: string[]
  /** What the page kept, to be opened again with it. */
  kept?: Record<string, string>
}
type Said = Record<string, unknown>
interface Shot { picture: string; wrong: string[] }
/** The page is written by a model, so it could send anything. */
function shotIn(said: Said | null): Shot | null {
  const { picture, wrong } = (said?.shot ?? {}) as Partial<Shot>
  if (typeof picture !== 'string' || !picture.startsWith('data:image/jpeg;base64,')) return null
  return { picture, wrong: Array.isArray(wrong) ? wrong.filter((w) => typeof w === 'string').map((w) => w.slice(0, 400)) : [] }
}
const words = (v: unknown, most: number) => (typeof v === 'string' ? v.slice(0, most) : undefined)

interface How {
  /** A model's own way to play it. */
  script?: string | null
  /** Of a game. */
  pictures?: boolean
  /** What the page kept before. Then nothing but the script is done, see core/src/plan. */
  kept?: Record<string, string> | null
}

/** `lines` is what the numbers of lines in its messages are about. */
async function openPage(address: string, lines: string, { script, pictures, kept }: How = {}): Promise<Found> {
  const frame = document.createElement('iframe')
  const [trouble, blocked] = [new Set<string>(), new Set<string>()]
  let hear: (said: Said) => void = () => {}
  const listen = (e: MessageEvent) => {
    const said = e.source === frame.contentWindow && (e.data as { creation?: Said } | null)?.creation
    if (!said || typeof said !== 'object') return
    if (typeof said.trouble === 'string' && trouble.size < TROUBLES && !ONLY_HERE.test(said.trouble)) {
      const line = typeof said.line === 'number' && !said.own ? lines.split('\n')[said.line - 1]?.trim().slice(0, 200) : ''
      trouble.add(line ? t.inLine(said.trouble.slice(0, 300), line) : said.trouble.slice(0, 300))
    }
    if (typeof said.blocked === 'string' && blocked.size < TROUBLES) blocked.add(said.blocked.slice(0, 200))
    if (kept && said.keep && typeof said.keep === 'object') {
      for (const [k, v] of Object.entries(said.keep)) {
        if (typeof v === 'string') kept[k] = v
        else delete kept[k]
      }
    }
    if (said.pressed === true) hear(said)
  }
  /** Null when the page didn't answer in time. */
  const tell = async (what: object, patience = STUCK) => {
    const answer = new Promise<Said>((go) => (hear = go))
    frame.contentWindow?.postMessage({ prometheus: what }, '*')
    return Promise.race([answer, wait(patience).then(() => null)])
  }
  const shots: Shot[] = []
  const shoot = async () => {
    const shot = pictures ? shotIn(await tell({ shoot: true })) : null
    if (shot) shots.push(shot)
  }
  /** What is only wrong at one moment can be a part of the game, such as a dark beginning. */
  const wrong = () => (shots[0]?.wrong ?? []).filter((w) => shots.every((s) => s.wrong.includes(w)))
  const found = (more: Partial<Found> = {}, ...first: string[]): Found => ({ seen: '', moves: null, blocked: [...blocked], wrong: wrong(), shots: shots.map((s) => s.picture), ...more, trouble: [...first, ...trouble] })
  /** True when it is a game, which then was begun and played for a moment. */
  const playGame = async () => {
    await wait(PAUSE)
    if ((await tell({ start: true }))?.game !== true) return false
    await wait(BEGUN)
    await shoot()
    await tell({ hold: true })
    await shoot()
    return true
  }
  window.addEventListener('message', listen)
  try {
    const loaded = new Promise((go) => frame.addEventListener('load', () => go(true), { once: true }))
    frame.src = address
    frame.sandbox.add('allow-scripts', 'allow-forms')
    frame.referrerPolicy = 'no-referrer'
    // it must not take the keyboard away from the person, and a browser stops the drawings of a page beside the window
    frame.inert = true
    frame.className = 'try-out'
    document.body.append(frame)
    if (!(await Promise.race([loaded, wait(STUCK).then(() => false)]))) return found({}, t.stuck)
    if (kept) {
      await wait(READY)
      const said = await tell({ play: script }, PLAYED)
      return said ? found({ returned: words(said.returned, 4000), broke: words(said.broke, 400), kept }) : found({ kept }, t.stuck)
    }
    let played: Partial<Found> = {}
    const isGame = !script && pictures === true && await playGame()
    for (const what of script ? [{ play: script }] : isGame ? [{ press: true }] : [{ press: true }, { press: true }]) {
      await wait(PAUSE)
      const said = await tell(what, script ? PLAYED : STUCK)
      if (!said) return found({}, t.stuck)
      played = { returned: words(said.returned, 4000), broke: words(said.broke, 400) }
      if (script && said.game === true) await shoot()
    }
    if (!script) await wait(PAUSE)
    const seen = await tell({ look: true })
    if (!seen) return found(played, t.stuck)
    const more = { ...played, seen: words(seen.seen, 2000) ?? '', moves: typeof seen.moves === 'boolean' ? seen.moves : null }
    return found(more, ...(seen.empty === true ? [t.empty] : seen.stands === true ? [t.stands] : []))
  } finally {
    frame.remove()
    window.removeEventListener('message', listen)
  }
}

/** A window that is minimized or covered may draw nothing, also when it says that it is in view. */
async function now(beside: boolean, pictures: boolean): Promise<Tried> {
  const drawn = new Promise<boolean>((go) => requestAnimationFrame(() => go(true)))
  return { beside, pictures, nothing: !(await Promise.race([drawn, wait(500).then(() => false)])) }
}

/** Null when there is nothing to open in it. */
async function tryOut({ chatId, messageId, body }: TryOut): Promise<string[] | null> {
  const { messages, versions } = await call<OpenChat>('chat', { id: chatId })
  const all = messages.map((m): Message => (m.id === messageId ? { ...m, body, steps: [], state: 'done', problem: null } : m))
  const { items, places } = findItems(all, null, versions)
  const missed = [...places].some(([ref, p]) => ref.startsWith(messageId) && p.change === 'missed')
  const made = items.filter((i) => (i.kind === 'web' || i.kind === 'diagram') && i.versions.at(-1)!.messageId === messageId).slice(0, PAGES)
  if (!made.length) return missed ? [t.missed] : null
  const trouble: string[] = missed ? [t.missed] : []
  for (const item of made) {
    const page = wholePage(items, item, item.versions.length - 1)
    trouble.push(...(await openPage(await shell<string>('preview', { page: withKept(page, {}, await now(false, false)) }), page.lines)).trouble)
  }
  return trouble
}

async function tryPage({ ask, html, script, beside, kept }: TryPage): Promise<Found> {
  const page = withLibraries(html)
  const how = await now(beside, !kept)
  return openPage(await shell<string>('preview', { page: withKept(page, kept ?? {}, how), ask }), page.html, { script, pictures: !kept, kept: kept && { ...kept } })
}

const answer = async (what: TryOut | TryPage | Made) => {
  if ('files' in what) return call('creation_pages', { ask: what.ask, pages: await madePages(what).catch(() => []) })
  if ('html' in what) return call('page_tried', { ask: what.ask, tried: await tryPage(what) })
  return call('creation_tried', { ask: what.ask, trouble: await tryOut(what).catch(() => null) })
}

/** One after the other, so that they don't slow each other down. */
let before: Promise<unknown> = Promise.resolve()

export function useTryingOut() {
  useEffect(() => {
    if (onPhone) return
    const open = (what: TryOut | TryPage | Made) => {
      // this opens nothing, so it needs no turn
      if ('files' in what) return void answer(what).catch(() => null)
      if ('html' in what) void call('page_tried', { ask: what.ask }).catch(() => null)
      before = before.then(() => answer(what)).catch(() => null)
    }
    openers.add(open)
    return () => void openers.delete(open)
  }, [])
}
