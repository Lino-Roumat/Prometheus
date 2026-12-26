// What 1.25.3 is about, made of the app's own parts with sample words.

import { text } from '../text'
import type { MemoryStep } from '../types'
import { Icon } from '../ui/Icon'
import { Nano, type Mood } from '../ui/Nano'
import { Button, CopyButton, IconButton } from '../ui/parts'

const t = text.tour.fixes

const DOING: [Mood, string][] = [
  ['code', text.agent.steps.coding(t.page)],
  ['read', text.agent.steps.reading(t.notes)],
  ['search', text.agent.steps.finding(t.word)],
  ['save', text.memory.now({ act: 'saved' } as MemoryStep)],
]

export const Doing = () => DOING.map(([mood, words]) => (
  <div key={mood} className="status"><Nano mood={mood} size={52} /><span data-live>{words}</span></div>
))

const Asked = () => <div className="bubble"><div className="words">{t.ask}</div></div>

export const Removing = () => (
  <div className="question">
    <Asked />
    <div className="under">
      <span className="question-actions">
        <CopyButton value="" label={text.chat.copyQuestion} />
        <IconButton icon="pen" label={text.chat.edit} />
        <IconButton icon="bin" label={text.going.remove} />
      </span>
    </div>
  </div>
)

export const Newest = () => (
  <>
    <div className="question"><Asked /></div>
    <div className="answer">
      <div className="status"><Nano mood="idle" size={52} /><span>{text.chat.stopped}</span></div>
      <div className="earlier"><p className="note">{text.going.earlier}</p><Button>{text.going.bringBack}</Button></div>
    </div>
  </>
)

export const Talking = () => (
  <section className="threads">
    <div className="aside-title"><h2>{text.threads.title}</h2><Button><Icon name="plus" size={16} />{text.threads.new}</Button></div>
    <ul className="tree">
      {[text.threads.main, t.ask].map((name) => <li key={name}><button type="button"><Icon name="speech" size={16} /><span>{name}</span></button></li>)}
    </ul>
  </section>
)
