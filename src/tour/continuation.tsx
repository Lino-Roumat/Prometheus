import { Answered } from '../cards/QuestionCard'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import '../steps/steps.css'

const [question, name] = text.tour.continuationExample

/** The real answered-card details followed by another thought in the same timeline. */
export const Continuation = () => (
  <div className="steps">
    <div className="step"><Icon name="bulb" /><span>{text.steps.thought(12_000)}</span><Icon name="right" size={16} /></div>
    <div className="step"><Icon name="question" /><span>{text.cards.steps.asked(1)}</span><Icon name="down" size={16} /></div>
    <div className="step-more"><Answered questions={[{ question, choices: [{ name }] }]} answers={[{ picked: [0] }]} /></div>
    <div className="step" data-now="true"><Icon name="bulb" /><span>{text.steps.thinking(8_000)}</span><Icon name="right" size={16} /></div>
  </div>
)
