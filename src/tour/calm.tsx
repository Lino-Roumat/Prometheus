import { Answered } from '../cards/QuestionCard'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import '../steps/steps.css'

const { asked, said } = text.tour

/** The steps of an answer, folded, with one answered question open. */
export const Calm = () => (
  <div className="steps">
    <div className="step"><Icon name="history" /><span>{text.steps.done(6)}</span><Icon name="right" size={16} /></div>
    <div className="step"><Icon name="bulb" /><span>{text.steps.thought(60_000)}</span><Icon name="right" size={16} /></div>
    <div className="step"><Icon name="question" /><span>{text.cards.steps.asked(1)}</span><Icon name="down" size={16} /></div>
    <div className="step-more"><Answered questions={[{ question: asked, choices: [] }]} answers={[{ words: said }]} /></div>
  </div>
)
