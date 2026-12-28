import { FileCard } from '../files/Files'
import { text } from '../text'

const t = text.tour

export const Own = () => <FileCard icon="diagram" name={t.chart} about={text.files.madeIn(t.knight, text.files.lines(2, 2))} onOpen={() => {}} onUndo={() => {}} />
