-- The person's skills: words that teach a model how to do one kind of task. Each is kept as it was when they got it,
-- and nothing changes it but them.
CREATE TABLE skills (
  id         TEXT PRIMARY KEY,
  -- the command, without its "/"
  name       TEXT NOT NULL UNIQUE,
  -- one line for the person, and one that tells a model when to use it
  about      TEXT NOT NULL,
  use_when   TEXT NOT NULL,
  words      TEXT NOT NULL,
  -- the same in fewer words, for models on this PC
  short      TEXT,
  maker      TEXT NOT NULL,
  icon       TEXT NOT NULL DEFAULT '',
  -- where it came from, as JSON
  origin     TEXT NOT NULL,
  needs      TEXT NOT NULL CHECK (needs IN ('', 'folder', 'programs')),
  is_on      INTEGER NOT NULL DEFAULT 1,
  -- a model may start it by itself
  alone      INTEGER NOT NULL,
  -- it was written in a chat with a model on this PC, and no service online has got it yet
  stays      INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  changed_at INTEGER NOT NULL,
  used_at    INTEGER NOT NULL DEFAULT 0
) STRICT;

-- What came with it, such as longer texts and programs.
CREATE TABLE skill_files (
  skill_id TEXT NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
  name     TEXT NOT NULL,
  data     BLOB NOT NULL,
  PRIMARY KEY (skill_id, name)
) STRICT;

-- The skill a question was asked with, as its words were then.
CREATE TABLE skill_uses (
  message_id TEXT PRIMARY KEY REFERENCES messages (id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  words      TEXT NOT NULL,
  stays      INTEGER NOT NULL
) STRICT;

-- The skills the person did not want for an answer, and from there on. Names, as JSON.
ALTER TABLE messages ADD COLUMN without TEXT;
