-- What a chat tells another one of its project, such as a decision that changed, or what was decided for a thread.
CREATE TABLE notes (
  id         TEXT PRIMARY KEY,
  -- the chat it is for
  chat_id    TEXT NOT NULL REFERENCES chats (id) ON DELETE CASCADE,
  -- the answer that told it
  message_id TEXT NOT NULL REFERENCES messages (id) ON DELETE CASCADE,
  words      TEXT NOT NULL,
  -- 1 when an answer that is being written there doesn't end without it
  urgent     INTEGER NOT NULL,
  -- the question it went along with
  heard      TEXT REFERENCES messages (id) ON DELETE SET NULL,
  created_at INTEGER NOT NULL
) STRICT;
CREATE INDEX notes_by_chat ON notes (chat_id, heard);
CREATE INDEX notes_by_question ON notes (heard);
CREATE INDEX notes_by_message ON notes (message_id);
