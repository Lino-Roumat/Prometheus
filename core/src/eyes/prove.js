// Goes through one point of a plan on the page itself, see core/src/plan. A model writes what to do and what to measure.
// Whether it is so is decided here, from what was measured before and after, and never by the model.
(() => {
  const wait = (ms) => new Promise((go) => window.setTimeout(go, ms))
  /** So long something may take until it can be seen, such as a blow that is drawn first. */
  const SOON = 3000
  /** What must not change is watched for this long. */
  const STAYS = 1000
  const SAID = 200
  /** What stood on the page when a check broke off says why, such as a hand without cards. */
  const SHOWS = 400

  const seen = (e) => e.checkVisibility({ opacityProperty: true, visibilityProperty: true })
  const plain = (words) => String(words).toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim()
  const PRESSED = 'button, a, [role=button], [onclick], input[type=button], input[type=submit], input[type=checkbox], input[type=radio], label, summary, select, option, li, td, div, span'

  /** An element, a way to find one, or the words on it, as somebody would name it who only sees the page. */
  __prometheus.find = (what) => {
    if (what instanceof Element) return what
    try {
      const all = [...document.querySelectorAll(what)]
      if (all.length) return all.find(seen) ?? all[0]
    } catch { /* then these are words */ }
    const wanted = plain(what)
    if (!wanted) return null
    const words = (e) => plain(e.innerText || e.value || e.getAttribute('aria-label') || '')
    const all = [...document.querySelectorAll(PRESSED)].filter(seen).map((e) => [e, words(e)])
    return (all.find(([, w]) => w === wanted) ?? all.filter(([, w]) => w.includes(wanted)).sort((a, b) => a[1].length - b[1].length)[0])?.[0] ?? null
  }

  /** As it is now. The page may go on changing the same list. */
  const copy = (v) => {
    if (v === undefined || typeof v === 'function') return null
    if (v instanceof Element) return v.innerText
    try { return JSON.parse(JSON.stringify(v instanceof Set || v instanceof Map ? [...v] : v)) } catch { return String(v) }
  }
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b)
  const number = (v) => (typeof v === 'number' ? v : typeof v === 'boolean' ? Number(v) : Array.isArray(v) ? v.length : Number(/-?\d+(?:[.,]\d+)?/.exec(String(v))?.[0]?.replace(',', '.') ?? NaN))
  const met = (want, a, b) => {
    if (typeof want === 'function') return want(a, b) === true
    if (want === 'falls') return number(b) < number(a)
    if (want === 'rises') return number(b) > number(a)
    if (want === 'stays') return same(a, b)
    if (want === 'changes') return !same(a, b)
    throw new Error(`want can't be ${JSON.stringify(want)}`)
  }
  /** The person reads it as well. */
  const words = (v) => {
    if (v === null || v === undefined || v === '') return 'nothing'
    if (typeof v !== 'object') return String(v)
    const all = Array.isArray(v) ? v.map(words) : Object.entries(v).map(([k, one]) => `${k}: ${words(one)}`)
    return all.join(', ') || 'nothing'
  }
  const said = (v, most = SAID) => words(v).replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim().slice(0, most)

  /** Runs a script with what is inside of it at the outer level, or the way it was when that can't be, see
      core/src/plan/open.rs. The first kind says that it began. */
  __prometheus.open = (inside, whole, later) => {
    const put = (words) => (document.currentScript?.parentNode ?? document.documentElement).append(Object.assign(document.createElement('script'), { textContent: words }))
    const go = () => {
      __prometheus.began = false
      put(inside)
      if (!__prometheus.began) put(whole)
      delete __prometheus.began
    }
    if (later && document.readyState === 'loading') document.addEventListener('DOMContentLoaded', go)
    else go()
  }

  __prometheus.prove = {
    check: (what) => what,
    fill: async (what, value) => {
      const found = __prometheus.find(what)
      if (!found) throw new Error(`Nothing on the page fits ${what}`)
      if (found.type === 'checkbox' || found.type === 'radio') found.checked = value !== false
      else found.value = value
      for (const name of ['input', 'change']) found.dispatchEvent(new Event(name, { bubbles: true }))
      await wait(20)
    },
    until: async (what, ms = 8000) => {
      for (const from = Date.now(); Date.now() - from < Math.min(ms, 20_000); await wait(50)) if (await what()) return true
      throw new Error(`This never came true: ${String(what).slice(0, 160)}`)
    },
    /** `now` was read before the page was closed and opened again. */
    prove: async (c, now) => {
      let at = 'start'
      try {
        if (now !== undefined) {
          await c.reopen()
          at = 'read'
          await wait(300)
          const after = copy(await c.read())
          return { ok: same(now, after), before: said(now), after: said(after) }
        }
        await c.start?.()
        at = 'read'
        const before = copy(await c.read())
        at = 'act'
        await c.act?.()
        at = 'read'
        let after = copy(await c.read())
        if (typeof c.reopen === 'function') return { now: after }
        const stays = c.want === 'stays'
        for (const from = Date.now(); Date.now() - from < (stays ? STAYS : SOON) && met(c.want, before, after) === stays; await wait(100)) after = copy(await c.read())
        return { ok: met(c.want, before, after), before: said(before), after: said(after) }
      } catch (e) {
        return { broke: String(e?.message ?? e).slice(0, 300), at, shows: said(document.body?.innerText, SHOWS) }
      }
    },
  }
})()
