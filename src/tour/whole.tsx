import { text } from '../text'
import { Icon } from '../ui/Icon'
import '../steps/steps.css'

const { wish, rogue } = text.tour

/** Somebody asks for a larger game, and it was played before the answer ended. */
export const Whole = () => (
  <>
    <div className="question"><div className="bubble">{wish}</div></div>
    <div className="steps"><div className="step"><Icon name="eye" /><span>{text.eyes.played(rogue)}</span></div></div>
  </>
)
