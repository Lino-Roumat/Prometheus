// Pictures for the tour of 1.29.0: a game somebody asked for, pointing at a thing in it, and its buttons.

import { text } from '../text'
import { Icon } from '../ui/Icon'
import { IconButton } from '../ui/parts'
import still from './game.webp'

const t = text.tour
const Game = ({ pointed = false }) => (
  <div className="tour-game">
    <img src={still} alt="" />
    {pointed && <i />}
  </div>
)

export const Asked = () => (
  <>
    <div className="tour-typed composer">{t.gameAsk}</div>
    <Game />
  </>
)

export const Pointed = () => (
  <>
    <Game pointed />
    <div className="composer">
      <div className="chips"><span className="chip"><Icon name="point" size={16} /><span>{t.gameThing}</span></span></div>
      <div className="tour-typed">{t.gameChange}</div>
    </div>
  </>
)

export const Shared = () => (
  <>
    <Game />
    <div className="game-controls tour-buttons">
      <IconButton icon="pause" label={text.panel.game.pause} />
      <IconButton icon="redo" label={text.panel.game.again} />
      <IconButton icon="share" label={text.panel.share.open} aria-pressed />
      <IconButton icon="full" label={text.panel.game.full} />
    </div>
  </>
)
