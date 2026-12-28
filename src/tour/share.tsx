import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Picture } from '../games/NewGame'
import '../games/games.css'

/** A game, and the one file it becomes. */
export const OneFile = () => (
  <div className="tour-file">
    <span><Picture kind="jump" /></span>
    <Icon name="right" size={28} />
    <div><Icon name="web" size={30} /><b>{text.tour.game}</b><small>{text.share.size(1_600_000)}</small></div>
  </div>
)
