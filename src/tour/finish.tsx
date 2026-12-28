import { List } from '../agent/ToDo'
import { explain, text } from '../text'
import { Button } from '../ui/parts'

const t = text.agent.toDo
const parts = text.tour.parts.map((name, n) => ({ name, done: n === 0 }))

export const Finish = () => <>
  <section className="to-do-card">
    <header><h2>{t.title}</h2><span className="muted">{t.count(1, parts.length)}</span></header>
    <List parts={parts} />
  </section>
  <div className="problem">
    <p>{explain({ code: 'step_limit' }).text}</p>
    <div className="actions"><Button>{text.going.goOn}</Button></div>
  </div>
</>
