-- A file of a project that a model wrote. What a model makes is a craft, wherever it is kept, so such a file stands on
-- the page of crafts as well.
CREATE TABLE made_files (
  file_id TEXT PRIMARY KEY REFERENCES files (id) ON DELETE CASCADE,
  -- where it was asked for. The file belongs to its project, so it outlives this chat
  chat_id TEXT REFERENCES chats (id) ON DELETE SET NULL,
  -- a model on this PC wrote it
  local   INTEGER NOT NULL,
  -- how the person wants it listed, the same as in `creations`. None of it changes the project's file
  pinned  INTEGER NOT NULL DEFAULT 0,
  hidden  INTEGER NOT NULL DEFAULT 0,
  deleted INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE INDEX made_files_by_chat ON made_files (chat_id);

-- Those from before are known by the step that added them, as long as it was not taken back.
INSERT INTO made_files (file_id, chat_id, local)
SELECT f.id, m.chat_id, coalesce(m.place = 'local', 0)
FROM (SELECT message_id, CASE WHEN json_valid(shown) THEN shown ELSE 'null' END AS shown FROM steps WHERE tool = 'add_to_prometheus') s
JOIN messages m ON m.id = s.message_id
JOIN files f ON f.id = json_extract(s.shown, '$.back.file')
WHERE json_extract(s.shown, '$.back.is') = 'new_file'
ON CONFLICT DO NOTHING;
