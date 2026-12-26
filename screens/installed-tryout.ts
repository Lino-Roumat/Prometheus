// The coding agent tries out a page in the installed Windows app, where the window and the way to a page are others than
// in the other tests. A pretend llama.cpp asks for it, once in view and once while the window is minimized.
// The app must be running with its browser open on port 9222, after "installed-play.ts prepare" made its project.

import http from 'node:http'
import { installedApp } from './installed.ts'

const SCRIPT = "let frames = 0; const draw = () => { frames++; requestAnimationFrame(draw) }; draw(); await wait(1000); return document.querySelector('h1').textContent + ' ' + (await fetch('.env').then((r) => r.text(), () => 'closed')) + (frames > 9 ? ' and moves' : ' and stands still')"

/** The tool it asks for first, then a few words. Everything else, such as a name for the chat, gets the words too. */
function said(body: any) {
  const from = body.messages.findLastIndex((m: any) => m.role === 'user')
  const done = body.messages.slice(from).some((m: any) => m.role === 'tool')
  const may = body.tools?.some((t: any) => t.function.name === 'try_page')
  const call = { index: 0, id: 'call0', type: 'function', function: { name: 'try_page', arguments: JSON.stringify({ page: 'index.html', script: SCRIPT }) } }
  return may && !done ? [{ delta: { tool_calls: [call] } }, { delta: {}, finish_reason: 'tool_calls' }] : [{ delta: { content: 'It sails.' } }, { delta: {}, finish_reason: 'stop' }]
}

const model = http.createServer(async (q, r) => {
  const json = (v: object, status = 200) => { r.writeHead(status, { 'content-type': 'application/json' }); r.end(JSON.stringify(v)) }
  if (q.url === '/v1/models') return json({ data: [{ id: 'pretend', owned_by: 'llamacpp' }] })
  if (q.url?.startsWith('/props')) return json({ total_slots: 1, chat_template: '', default_generation_settings: { n_ctx: 32768 } })
  if (q.url !== '/v1/chat/completions') return json({}, 404)
  let body = ''
  for await (const part of q) body += part
  r.writeHead(200, { 'content-type': 'text/event-stream' })
  for (const choice of said(JSON.parse(body))) r.write(`data: ${JSON.stringify({ choices: [{ index: 0, finish_reason: null, ...choice }] })}\n\n`)
  r.end('data: [DONE]\n\n')
})
await new Promise<void>((ok, no) => model.on('error', no).listen(8080, '127.0.0.1', ok))

const app = await installedApp()
const invoke = (name: string, args: object = {}) => app.evaluate(([n, a]) => (window as any).__TAURI_INTERNALS__.invoke(n, a), [name, args] as const) as Promise<any>
const call = (name: string, args: object = {}) => invoke('call', { name, args })

/** What the step of a new answer says about the page. */
async function tries() {
  const project = (await call('projects')).find((p: any) => p.folder)
  const { chat } = await call('ask', { projectId: project.id, text: 'Does it sail?', model: 'llamacpp::pretend', effort: 'off' })
  for (const end = Date.now() + 120_000; Date.now() < end; await new Promise((ok) => setTimeout(ok, 500))) {
    const { messages, running } = await call('chat', { id: chat.id })
    if (!running && messages.at(-1).state !== 'waiting') return messages.at(-1)
  }
  throw new Error('It took too long')
}

const wrong: string[] = []
await call('sources')
for (const how of ['in view', 'minimized']) {
  if (how === 'minimized') await invoke('minimize')
  await new Promise((ok) => setTimeout(ok, 1000))
  const hidden = await app.evaluate(async () => `${document.hidden}, draws: ${await Promise.race([new Promise((ok) => requestAnimationFrame(() => ok(true))), new Promise((ok) => setTimeout(() => ok(false), 1000))])}`)
  const answer = await tries()
  const [step] = answer.steps
  // its script ran, and it got no passwords
  const held = step?.tool === 'try_page' && step.state === 'done' && step.shown.returned === 'Sailing closed and moves' && !step.shown.trouble.length
  console.log(held ? 'held ' : 'WRONG', how, `(hidden: ${hidden})`, held ? '' : JSON.stringify(answer))
  if (!held) wrong.push(how)
}
// in view again and as large as before, so that it can be closed like any other window
await invoke('maximize')
await invoke('maximize')
console.log(wrong.length ? `WRONG: ${wrong.join('; ')}` : 'Pages are tried out.')
process.exit(wrong.length ? 1 : 0)
