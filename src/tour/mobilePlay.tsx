import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Button } from '../ui/parts'
import '../play/play.css'

export const MobilePlayPicture = () => <div className="sent apps">
  <div><Icon name="play" filled /><div><b>{text.tour.mobilePlayExample}</b><span className="muted">{text.play.onPhone}</span></div>
    <Button kind="main">{text.play.play}</Button>
  </div>
</div>
