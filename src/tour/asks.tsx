import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Button } from '../ui/parts'
import '../agent/agent.css'

const t = text.did.ask

export const Asks = () => (
  <section className="ask-card">
    <div>
      <h2><Icon name="pen" />{t.addInstructions(text.tour.project)}</h2>
      <p className="muted">{t.instructionsWhy}</p>
    </div>
    <dl><div><dt>{t.added}</dt><dd>{text.tour.instruction}</dd></div></dl>
    <div className="actions">
      <Button kind="main">{t.add}</Button>
      <Button>{t.leave}</Button>
    </div>
  </section>
)
