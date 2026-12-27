import { text } from '../text'

export const Review = () => (
  <div className="answer">
    <strong>{text.tour.coverage}</strong>
    <p>{text.tour.gap}</p>
    <code>{text.tour.sample}</code>
  </div>
)
