// Opens pages where nobody sees them, presses their buttons and keys, and says what went wrong, because a model can't
// see from reading whether a page works. Max asks for it with the pages of an answer (core/src/chat/max/open.rs), and the
// coding agent with a page of its folder (core/src/agent/pages.rs), which it can also play with a script of its own.

import { useEffect } from 'react'
import { openers } from '../ears'
import { call, shell } from '../host'
import { onPhone } from '../phone/on'
import { text } from '../text'
import type { Message, OpenChat, Step, TryGame, TryOut, TryPage } from '../types'
import { wait } from '../ui/wait'
import { isGame } from './game'
import { findItems } from './items'
import { withLibraries } from './libraries'
import { withOwn } from './own'
import { wholePage, withKept, type Tried } from './page'

const t = text.tryOut
/** What one answer opens at most, and how many troubles of each are told. */
const PAGES = 3
const TROUBLES = 4
/** Long enough for its first pictures, and for what a button begins. */
const PAUSE = 1200
/** A page that says nothing for this long is caught in a loop. */
const STUCK = 12_000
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
  /** How its biggest drawing looks, for a model that can see. */
  picture?: string
}
type Said = Record<string, unknown>
const words = (v: unknown, most: number) => (typeof v === 'string' ? v.slice(0, most) : undefined)

/** `lines` is what the numbers of lines in its messages are about. */
async function openPage(address: string, lines: string, script: string | null = null): Promise<Found> {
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
    if (said.pressed === true) hear(said)
  }
  /** Null when the page didn't answer in time. */
  const tell = async (what: object, patience = STUCK) => {
    const answer = new Promise<Said>((go) => (hear = go))
    frame.contentWindow?.postMessage({ prometheus: what }, '*')
    return Promise.race([answer, wait(patience).then(() => null)])
  }
  const found = (more: Partial<Found> = {}, ...first: string[]): Found => ({ seen: '', moves: null, blocked: [...blocked], ...more, trouble: [...first, ...trouble] })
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
    let played: Partial<Found> = {}
    for (const what of script ? [{ play: script }] : [{ press: true }, { press: true }]) {
      await wait(PAUSE)
      const said = await tell(what, script ? PLAYED : STUCK)
      if (!said) return found({}, t.stuck)
      played = { returned: words(said.returned, 4000), broke: words(said.broke, 400) }
    }
    if (!script) await wait(PAUSE)
    const seen = await tell({ look: true })
    if (!seen) return found(played, t.stuck)
    const more = { ...played, seen: words(seen.seen, 2000) ?? '', moves: typeof seen.moves === 'boolean' ? seen.moves : null, ...(typeof seen.picture === 'string' && { picture: seen.picture }) }
    const problems = Array.isArray(seen.problems) ? seen.problems.slice(0, TROUBLES).flatMap((p) => words(p, 600) ?? []) : []
    return found(more, ...(seen.empty === true ? [t.empty] : seen.stands === true ? [t.stands] : []), ...problems)
  } finally {
    frame.remove()
    window.removeEventListener('message', listen)
  }
}

/** A window that is minimized or covered may draw nothing, also when it says that it is in view. */
async function drawn(beside: boolean): Promise<Tried> {
  const picture = new Promise<boolean>((go) => requestAnimationFrame(() => go(true)))
  return { beside, nothing: !(await Promise.race([picture, wait(500).then(() => false)])) }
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
    const page = await withOwn(wholePage(items, item, item.versions.length - 1), messageId)
    trouble.push(...(await openPage(await shell<string>('preview', { page: withKept(page, {}, await drawn(false)) }), page.lines)).trouble)
  }
  return trouble
}

/** The newest game of the chat with what this answer changes in it, and the changes that have no place in it. */
async function tryGame({ chatId, messageId, body, script }: TryGame): Promise<{ tried?: Found; missed?: string[] }> {
  const { messages, versions } = await call<OpenChat>('chat', { id: chatId })
  const until = (steps: (s: Step[]) => Step[]) =>
    findItems(messages.map((m): Message => (m.id === messageId ? { ...m, body, steps: steps(m.steps.filter((s) => s.state !== 'running')), state: 'done', problem: null } : m)), null, versions).items
  const now = { tool: 'try_game', state: 'done', bodyAt: body.length, round: Infinity, shown: null } as unknown as Step
  const all = until((steps) => [...steps, now])
  const plays = all.map((item) => ({ item, page: item.kind === 'web' ? wholePage(all, item, item.versions.length - 1) : null })).filter(({ page }) => page && isGame(page))
  const game = plays.findLast(({ item }) => item.versions.at(-1)!.messageId === messageId) ?? plays.at(-1)
  const missed = until((steps) => steps).flatMap(({ lost }) => (lost?.messageId === messageId ? lost.swaps : [])).map(({ find }) => find.trim().split('\n')[0]!.trim() || '(empty)').slice(0, PAGES * 2)
  if (!game?.page) return { missed }
  const address = await shell<string>('preview', { page: withKept(await withOwn(game.page, messageId), {}, await drawn(false)) })
  return { tried: await openPage(address, game.page.lines, script), missed }
}

async function tryPage({ ask, html, script }: TryPage): Promise<Found> {
  const page = withLibraries(html)
  return openPage(await shell<string>('preview', { page: withKept(page, {}, await drawn(true)), ask }), page.html, script)
}

const answer = async (what: TryOut | TryPage | TryGame) => {
  if ('body' in what && 'script' in what) return call('game_tried', { ask: what.ask, ...(await tryGame(what)) })
  if ('html' in what) return call('page_tried', { ask: what.ask, tried: await tryPage(what) })
  return call('creation_tried', { ask: what.ask, trouble: await tryOut(what).catch(() => null) })
}

/** One after the other, so that they don't slow each other down. */
let before: Promise<unknown> = Promise.resolve()

export function useTryingOut() {
  useEffect(() => {
    if (onPhone) return
    const open = (what: TryOut | TryPage | TryGame) => {
      if ('html' in what) void call('page_tried', { ask: what.ask }).catch(() => null)
      before = before.then(() => answer(what)).catch(() => null)
    }
    openers.add(open)
    return () => void openers.delete(open)
  }, [])
}
