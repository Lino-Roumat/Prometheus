-- Search only the readable parts of current documents. Do not copy drafts, linked chats,
-- previous file versions or the names of excluded archive entries into the index.
CREATE INDEX by_project_file ON project_files(file_id);
CREATE INDEX by_message_file ON message_files(file_id);
CREATE VIEW document_text AS
SELECT f.id, f.name,
  CASE WHEN f.mime <> 'application/zip' THEN f.text
       WHEN json_valid(f.text) THEN (
         SELECT group_concat(json_extract(value, '$.name') || char(10) || json_extract(value, '$.text'), char(10))
         FROM json_each(f.text, '$.files'))
  END AS body
FROM files f
WHERE f.kind = 'text' AND NOT EXISTS (SELECT 1 FROM links WHERE file_id=f.id)
  AND (EXISTS (SELECT 1 FROM project_files WHERE file_id=f.id)
    OR EXISTS (SELECT 1 FROM message_files WHERE file_id=f.id));

-- A stable slot keeps updates and deletes from scanning every indexed document.
CREATE TABLE catalog_ids (
  slot INTEGER PRIMARY KEY,
  kind TEXT NOT NULL,
  source TEXT NOT NULL,
  UNIQUE(kind, source)
) STRICT;
CREATE VIRTUAL TABLE catalog USING fts5(title, body, tokenize = "unicode61 remove_diacritics 2");
CREATE TRIGGER catalog_remove AFTER DELETE ON catalog_ids BEGIN
  DELETE FROM catalog WHERE rowid=old.slot;
END;
CREATE TRIGGER catalog_project AFTER INSERT ON catalog_ids WHEN new.kind='project' BEGIN
  INSERT INTO catalog(rowid, title, body)
  SELECT new.slot, name, about FROM projects WHERE id=new.source;
END;
CREATE TRIGGER catalog_document AFTER INSERT ON catalog_ids WHEN new.kind='document' BEGIN
  INSERT INTO catalog(rowid, title, body)
  SELECT new.slot, name, body FROM document_text WHERE id=new.source;
END;
CREATE TRIGGER catalog_note AFTER INSERT ON catalog_ids WHEN new.kind='note' BEGIN
  INSERT INTO catalog(rowid, title, body)
  SELECT new.slot, '', words FROM notes WHERE id=new.source AND heard IS NOT NULL;
END;

CREATE TRIGGER project_added AFTER INSERT ON projects BEGIN
  INSERT INTO catalog_ids(kind, source) VALUES ('project',new.id);
END;
CREATE TRIGGER project_text AFTER UPDATE OF name, about ON projects
WHEN old.name <> new.name OR old.about <> new.about BEGIN
  UPDATE catalog SET title=new.name, body=new.about
  WHERE rowid=(SELECT slot FROM catalog_ids WHERE kind='project' AND source=new.id);
END;
CREATE TRIGGER project_removed AFTER DELETE ON projects BEGIN
  DELETE FROM catalog_ids WHERE kind='project' AND source=old.id;
END;

-- A note becomes visible beside the receiving question. The search also checks
-- that both chats still belong to the same project.
CREATE TRIGGER note_added AFTER INSERT ON notes WHEN new.heard IS NOT NULL BEGIN
  INSERT INTO catalog_ids(kind, source) VALUES ('note',new.id);
END;
CREATE TRIGGER note_changed AFTER UPDATE OF heard, words ON notes BEGIN
  DELETE FROM catalog_ids WHERE kind='note' AND source=old.id;
  INSERT INTO catalog_ids(kind, source) SELECT 'note',new.id WHERE new.heard IS NOT NULL;
END;
CREATE TRIGGER note_removed AFTER DELETE ON notes BEGIN
  DELETE FROM catalog_ids WHERE kind='note' AND source=old.id;
END;

CREATE TRIGGER document_in_project AFTER INSERT ON project_files BEGIN
  INSERT INTO catalog_ids(kind, source) SELECT 'document',id FROM document_text
  WHERE id=new.file_id ON CONFLICT DO NOTHING;
END;
CREATE TRIGGER document_in_chat AFTER INSERT ON message_files BEGIN
  INSERT INTO catalog_ids(kind, source) SELECT 'document',id FROM document_text
  WHERE id=new.file_id ON CONFLICT DO NOTHING;
END;
CREATE TRIGGER document_left_project AFTER DELETE ON project_files BEGIN
  DELETE FROM catalog_ids WHERE kind='document' AND source=old.file_id
    AND NOT EXISTS (SELECT 1 FROM document_text WHERE id=old.file_id);
END;
CREATE TRIGGER document_left_chat AFTER DELETE ON message_files BEGIN
  DELETE FROM catalog_ids WHERE kind='document' AND source=old.file_id
    AND NOT EXISTS (SELECT 1 FROM document_text WHERE id=old.file_id);
END;
CREATE TRIGGER document_changed AFTER UPDATE OF name, text ON files BEGIN
  UPDATE catalog SET title=new.name, body=(SELECT body FROM document_text WHERE id=new.id)
  WHERE rowid=(SELECT slot FROM catalog_ids WHERE kind='document' AND source=new.id);
END;

INSERT INTO catalog_ids(kind,source) SELECT 'project',id FROM projects;
INSERT INTO catalog_ids(kind,source) SELECT 'document',id FROM document_text;
INSERT INTO catalog_ids(kind,source) SELECT 'note',id FROM notes WHERE heard IS NOT NULL;
