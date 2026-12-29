interface Batch {
  revision: string
  next: number | null
}

/** Offsets only make sense within one revision. Keep the last complete list on screen
 * until a whole new one is ready. Discard old batches on a change or cancellation. */
export async function scan<Page extends Batch, List>(
  read: (from: number) => Promise<Page>,
  begin: (first: Page) => List,
  append: (list: List, page: Page) => void,
  current: () => boolean,
): Promise<List | undefined> {
  while (current()) {
    let page = await read(0)
    if (!current()) return
    const list = begin(page)
    const revision = page.revision
    for (;;) {
      append(list, page)
      if (page.next === null) return list
      page = await read(page.next)
      if (!current()) return
      if (page.revision !== revision) break
    }
  }
}
