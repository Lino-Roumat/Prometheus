-- Pairs of end position (UTF-16 units) and elapsed milliseconds. Older answers have only the total.
ALTER TABLE messages ADD COLUMN thought_times TEXT;
