-- Pictures Prometheus took of a game while it tried it out. Small, and gone with the answer they belong to.
CREATE TABLE shots (
  id         TEXT NOT NULL,
  message_id TEXT NOT NULL REFERENCES messages (id) ON DELETE CASCADE,
  data       BLOB NOT NULL,
  -- a copy of the conversation has the same pictures
  PRIMARY KEY (id, message_id)
) STRICT;
CREATE INDEX shots_by_message ON shots (message_id);
