export const scan = {
  pick: ['PDF page', 'Attach a single page as a picture'],
  number: 'Page number',
  add: 'Attach page',
  failed: 'Check the page number and make sure the PDF is readable and unlocked.',
  needs: 'Choose a model that can see pictures before sending.',
  here: (name: string) => 'The page picture goes to ' + name + ' on your PC when you send.',
  away: (name: string) => 'When you send, the page picture goes online to ' + name + '.',
  saved: 'The picture is stored on the PC with your draft or chat. Later answers can use it again, including if you switch to an online model.',
}
