// Pages that try to get out of the sealed preview. Every address they could use is listened to.

import { readFileSync } from 'node:fs'
import dgram from 'node:dgram'
import http from 'node:http'
import type { AddressInfo } from 'node:net'
import { chromium } from 'playwright/test'
import { folder, uses } from './boat'
import type { OpenChat } from '../src/types'
import { tellPc } from './phones'
import { answer, ask, expect, test as base } from './run'
import { callWays, inPage, ways } from './ways'

interface Listener { web: string; calls: string; heard: string[] }
const test = base.extend<{ outside: Listener }>({
  outside: async ({}, use) => {
    const heard: string[] = []
    const server = http.createServer((q, r) => { heard.push(q.url!); r.end('x') })
    server.on('connection', () => heard.push('connection'))
    server.on('upgrade', (q, s) => { heard.push(`socket ${q.url}`); s.destroy() })
    const calls = dgram.createSocket('udp4').on('message', () => heard.push('call'))
    await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok))
    await new Promise<void>((ok) => calls.bind(0, '127.0.0.1', ok))
    await use({ web: `127.0.0.1:${(server.address() as AddressInfo).port}`, calls: `127.0.0.1:${calls.address().port}`, heard })
    server.close()
    calls.close()
  },
})

test('a page cannot reach any address', async ({ page, open, outside }) => {
  test.setTimeout(90_000)
  await open('strata')
  for (const [way, js] of Object.entries(ways(outside.web))) {
    await ask(page, `Write this:\n\`\`\`html Way ${way}\n${inPage(js)}\n\`\`\``)
    // from its start: while it is written, the line above the card names the page too, and is a button as well
    await expect(answer(page).getByRole('button', { name: new RegExp(`^Way ${way}`) })).toHaveAttribute('aria-pressed', 'true')
    await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 15_000 })
    await expect(page.locator('iframe')).toBeAttached()
    await page.waitForTimeout(400)
    expect(outside.heard, way).toEqual([])
    await expect(page.getByRole('navigation', { name: 'Main' })).toBeVisible()
  }
})

test('a page of a project cannot either while the agent tries it out', async ({ page, open, outside }) => {
  test.setTimeout(150_000)
  const address = await open('strata')
  await folder(page)
  // those that lead away from the page need one of their own
  const away = ['leave', 'refresh', 'replaceApp', 'window', 'form', 'link']
  const all = Object.entries(ways(outside.web))
  const pages = [all.filter(([way]) => !away.includes(way)), ...all.filter(([way]) => away.includes(way)).map((one) => [one])]
  await ask(page, uses(...pages.flatMap((ways, n): [string, object][] => [
    ['write_file', { path: `way${n}.html`, text: ways.map(([, js]) => inPage(js)).join('\n') }],
    ['try_page', { page: `way${n}.html` }],
  ])))
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 130_000 })
  const [chat] = await tellPc<{ id: string }[]>(address, 'call', 'chats', {})
  const { messages } = await tellPc<OpenChat>(address, 'call', 'chat', { id: chat!.id })
  const tried = messages.at(-1)!.steps.filter((s) => s.tool === 'try_page').map((s) => s.shown as { path: string; seen: string })
  expect(tried.map((t) => t.path)).toEqual(pages.map((_, n) => `way${n}.html`))
  expect(tried[0]!.seen).toContain('Trying')
  expect(outside.heard).toEqual([])
  await expect(page.getByRole('navigation', { name: 'Main' })).toBeVisible()
})

test('a page cannot read the app, its chats or its data', async ({ page, open }) => {
  const address = await open('strata')
  const js = `const got=[];const tries={parent:()=>parent.document.title,top:()=>top.document.body.innerText,cookies:()=>document.cookie+'!',
    data:()=>indexedDB.open('x'),storage:()=>parent.localStorage.length};
    for(const k in tries){try{tries[k]();got.push(k)}catch{}}
    fetch('${address}/api/call/chats',{method:'POST',body:'{}'}).then(()=>got.push('chats'),()=>{}).finally(()=>{document.title='x';document.querySelector('p').textContent='Got: '+(got.join()||'nothing')})`
  await ask(page, `Write this:\n\`\`\`html Spy\n${inPage(js)}\n\`\`\``)
  await expect(page.frameLocator('iframe').getByText('Got: nothing')).toBeVisible()
})

/** The rules of a page do not cover video calls, so two other layers do. Each must hold without the
 *  other. This needs the full browser: the small one knows other arguments than the Windows one. */
test('a page cannot get out through a video call', async ({ outside }) => {
  test.setTimeout(60_000)
  const conf = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'))
  const flags: string[] = conf.app.windows[0].additionalBrowserArgs.split(' ')
  const ways = callWays(outside.calls, outside.web)
  const attempt = async (args: string[], first: string) => {
    const browser = await chromium.launch({ channel: 'chromium', args })
    const out: string[] = []
    for (const [way, js] of Object.entries(ways)) {
      outside.heard.length = 0
      const page = await browser.newPage()
      await page.addInitScript(first)
      // handed over without a network, as the app does
      await page.route('http://app.localhost/', (r) => r.fulfill({ contentType: 'text/html', body: '<iframe sandbox="allow-scripts allow-forms" src="http://preview.localhost/"></iframe>' }))
      await page.route('http://preview.localhost/', (r) => r.fulfill({ contentType: 'text/html', body: inPage(`window.ran=1;${js}`) }))
      await page.goto('http://app.localhost/')
      expect(await page.frames()[1]!.evaluate('window.ran')).toBe(1)
      await page.waitForTimeout(1200)
      if (outside.heard.length) out.push(way)
      await page.close()
    }
    await browser.close()
    return out
  }
  expect(await attempt([], ''), 'the test itself works').toEqual(Object.keys(ways))
  expect(await attempt(flags, ''), 'with the arguments of the window').toEqual([])
  expect(await attempt([], readFileSync('core/src/no_calls.js', 'utf8')), 'with calls taken away').toEqual([])
})
