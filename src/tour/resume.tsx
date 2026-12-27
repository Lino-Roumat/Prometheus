import { text } from '../text'
import { Button } from '../ui/parts'

export const Resume = () => (
  <div className="answer">
    <p>{text.tour.sample}</p>
    <Button>{text.github.start.resume}</Button>
  </div>
)
