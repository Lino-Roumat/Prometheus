-- Which words of other conversations went along with a question: only where they are, because words belong to the
-- conversation they were said in, and go with it. On the answer, so that another try looks again.
ALTER TABLE messages ADD COLUMN found TEXT;
