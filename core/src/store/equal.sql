-- A project has no main chat any more. What was one is a conversation like the others, with the name it had in the lists
-- instead of that of its project. The column stays, and is 0 from now on.
DELETE FROM words WHERE message_id = '' AND chat_id IN (SELECT id FROM chats WHERE main = 1);
INSERT INTO words (body, chat_id, message_id) SELECT 'Main chat', id, '' FROM chats WHERE main = 1;
UPDATE chats SET title = 'Main chat', named = 1, main = 0 WHERE main = 1;

-- The question in the thread that holds the job. NULL for jobs from before, but the first.
ALTER TABLE jobs ADD COLUMN question TEXT;
-- 1 when the thread began with it. A conversation that was there before can be given one too, and stays on its own.
ALTER TABLE jobs ADD COLUMN began INTEGER NOT NULL DEFAULT 0;
UPDATE jobs SET began = 1, question = (SELECT id FROM messages WHERE chat_id = jobs.thread_id AND parent_id IS NULL AND written_by = 'job' AND copy_of IS NULL ORDER BY rowid LIMIT 1)
WHERE rowid IN (SELECT min(rowid) FROM jobs GROUP BY thread_id)
  AND EXISTS (SELECT 1 FROM messages WHERE chat_id = jobs.thread_id AND parent_id IS NULL AND copy_of IS NULL AND written_by = 'job');
CREATE INDEX jobs_by_question ON jobs (question);
