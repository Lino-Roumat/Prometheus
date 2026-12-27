// What 1.28.0 is about, made of the app's own parts with sample words.

import '../skills/skills.css'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Nano } from '../ui/Nano'
import { Button } from '../ui/parts'

const t = text.tour.skills

export const Typing = () => (
  <>
    <div className="menu commands">
      <div>
        {t.list.map(([icon, name, about], n) => (
          <span key={name} className="item" aria-selected={!n}><i><Icon name={icon} /></i><span><b>/{name}</b><small>{about}</small></span></span>
        ))}
      </div>
    </div>
    <div className="composer"><div className="tour-typed">/</div></div>
  </>
)

export const Asking = () => (
  <>
    <div className="question"><div className="bubble"><div className="words">{t.ask}</div></div></div>
    <div className="answer">
      <div className="status"><Nano mood="idle" size={52} /><span>{text.chat.worked(9000)}</span></div>
      <div className="step used-skill"><Icon name="cap" /><span>{text.skills.step.used(t.used)}</span><button type="button" className="quiet">{text.skills.step.without}</button></div>
    </div>
  </>
)

export const Saving = () => (
  <section className="ask-card skill-card">
    <h2><Icon name="cap" />{text.skills.card.title}</h2>
    <label className="field">{text.skills.form.name}<input readOnly value={t.trip} /><small className="muted">{text.skills.form.command(t.trip)}</small></label>
    <label className="field">{text.skills.form.when}<input readOnly value={t.when} /></label>
    <div className="actions"><Button kind="main">{text.skills.card.save}</Button><Button>{text.skills.card.try}</Button><Button>{text.skills.card.drop}</Button></div>
  </section>
)
