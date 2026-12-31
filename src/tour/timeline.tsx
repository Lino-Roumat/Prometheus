import { text } from '../text'
import { Icon, type IconName } from '../ui/Icon'
import '../steps/steps.css'

const Line = ({ icon, words, now = false }: { icon: IconName; words: string; now?: boolean }) => (
  <div className="step" data-now={now}><Icon name={icon} /><span>{words}</span><Icon name="right" size={16} /></div>
)

/** A later thought with its earlier activity, including the editable plan. */
export const Timeline = () => (
  <div className="steps">
    <Line icon="bulb" words={text.steps.thought(15_000)} />
    <Line icon="list" words={`${text.plan.title} · ${text.plan.points(2)}`} />
    <Line icon="bulb" words={text.steps.thinking(47_000)} now />
  </div>
)
