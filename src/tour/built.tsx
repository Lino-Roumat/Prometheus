import { text } from '../text'
import { Icon, type IconName } from '../ui/Icon'
import '../steps/steps.css'

const t = text.agent.steps

const Line = ({ icon, words }: { icon: IconName; words: string }) => <div className="step"><Icon name={icon} /><span>{words}</span></div>

/** A game can use just the tested pieces that it needs. */
export const Blocks = () => (
  <div className="steps">
    <Line icon="fresh" words={t.madeAll(['index.html', 'game-map.js', 'game-turns.js', 'game-fight.js'])} />
    <Line icon="eye" words={t.played('index.html')} />
  </div>
)
