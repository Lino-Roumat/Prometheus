import { text } from '../text'
import { Icon, type IconName } from '../ui/Icon'
import '../steps/steps.css'

const { cards, cardsError } = text.tour

const Line = ({ icon, words }: { icon: IconName; words: string }) => <div className="step"><Icon name={icon} /><span>{words}</span></div>

/** The steps of an answer whose card game did not start, and was repaired. */
export const Played = () => (
  <div className="steps">
    <Line icon="eye" words={text.eyes.broken(cards, 1)} />
    <div className="step-more">{cardsError}</div>
    <Line icon="eye" words={text.eyes.played(cards)} />
  </div>
)
