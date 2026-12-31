import { text } from '../text'
import { Icon, type IconName } from '../ui/Icon'
import '../steps/steps.css'

const { game } = text.tour
const t = text.agent.steps

const Line = ({ icon, words }: { icon: IconName; words: string }) => <div className="step"><Icon name={icon} /><span>{words}</span></div>

/** The steps of a game that was asked for in a chat and got a folder of its own. */
export const Built = () => (
  <div className="steps">
    <Line icon="folder" words={t.started(game)} />
    <Line icon="fresh" words={t.madeAll(['index.html', 'cards.js', 'style.css'])} />
    <Line icon="eye" words={t.played('index.html')} />
  </div>
)

/** A game can use just the tested pieces that it needs. */
export const Blocks = () => (
  <div className="steps">
    <Line icon="fresh" words={t.madeAll(['index.html', 'game-map.js', 'game-turns.js', 'game-fight.js'])} />
    <Line icon="eye" words={t.played('index.html')} />
  </div>
)
