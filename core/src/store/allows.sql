-- The person pressed "Allow changes" after this question, so a review before it no longer keeps the chat read-only.
ALTER TABLE messages ADD COLUMN allows INTEGER NOT NULL DEFAULT 0;
