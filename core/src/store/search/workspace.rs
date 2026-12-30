//! Search for a person. Keep model recall and its sharing rules on their existing paths.
use super::{query, Connection, Result, Store};
use rusqlite::{params, Row};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Scope {
    kind: String,
    project_id: Option<String>,
    after: Option<i64>,
    before: Option<i64>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Hit {
    kind: String,
    id: String,
    title: String,
    excerpt: String,
    updated_at: i64,
    project_id: Option<String>,
    chat_id: Option<String>,
    message_id: Option<String>,
    #[serde(skip)]
    rank: f64,
}

#[derive(Serialize)]
pub(crate) struct Page {
    revision: String,
    rows: Vec<Hit>,
}

fn read(r: &Row) -> rusqlite::Result<Hit> {
    Ok(Hit {
        kind: r.get(0)?, id: r.get(1)?, title: r.get(2)?, excerpt: r.get(3)?,
        updated_at: r.get(4)?, project_id: r.get(5)?, chat_id: r.get(6)?,
        message_id: r.get(7)?, rank: r.get(8)?,
    })
}

// ORDER BY rank lets FTS5 deliver the best matches first. Do not generate a
// snippet for every message in the database before applying the result limit.
const CONVERSATIONS: &str = "
    SELECT CASE WHEN w.message_id='' THEN 'chat' ELSE 'message' END,
      coalesce(nullif(w.message_id,''),c.id), c.title,
      CASE WHEN w.message_id='' THEN '' ELSE substr(snippet(words,0,'','','…',16),1,480) END,
      coalesce(m.created_at,c.updated_at) AS stamp, c.project_id, c.id, m.id, w.rank
    FROM words w CROSS JOIN chats c ON c.id=w.chat_id
    LEFT JOIN messages m ON m.id=w.message_id AND m.chat_id=c.id
    WHERE words MATCH ?1 AND (?2='all' OR (?2='chat' AND w.message_id='') OR (?2='message' AND w.message_id<>''))
      AND (?3 IS NULL OR c.project_id=?3)
      AND (?4 IS NULL OR stamp>=?4) AND (?5 IS NULL OR stamp<?5)
      AND (w.message_id='' OR m.id IS NOT NULL)
    ORDER BY w.rank";

// Resolve ownership from live rows, so moving a chat or removing a file changes
// what a project search can find without copying documents for each branch.
const LIBRARY: &str = "
    WITH hits AS MATERIALIZED (
      SELECT i.kind, i.source, catalog.title, substr(snippet(catalog,1,'','','…',16),1,480) AS excerpt,
             bm25(catalog,6.0,1.0) AS relevance
      FROM catalog JOIN catalog_ids i ON i.slot=catalog.rowid
      WHERE catalog MATCH ?1 AND (?2='all' OR i.kind=?2)
    ), owners(kind,source,title,excerpt,stamp,project,chat,message,relevance) AS (
      SELECT h.kind,h.source,h.title,h.excerpt,p.updated_at,p.id,NULL,NULL,h.relevance
        FROM hits h JOIN projects p ON p.id=h.source WHERE h.kind='project'
      UNION ALL
      SELECT h.kind,h.source,h.title,h.excerpt,coalesce(f.changed_at,p.created_at),p.project_id,NULL,NULL,h.relevance
        FROM hits h JOIN project_files p ON p.file_id=h.source JOIN files f ON f.id=p.file_id
        WHERE h.kind='document'
      UNION ALL
      SELECT h.kind,h.source,h.title,h.excerpt,coalesce(f.changed_at,m.created_at),c.project_id,c.id,m.id,h.relevance
        FROM hits h JOIN message_files x ON x.file_id=h.source JOIN files f ON f.id=x.file_id
        JOIN messages m ON m.id=x.message_id JOIN chats c ON c.id=m.chat_id
        WHERE h.kind='document'
      UNION ALL
      SELECT h.kind,h.source,c.title,h.excerpt,n.created_at,c.project_id,c.id,n.heard,h.relevance
        FROM hits h JOIN notes n ON n.id=h.source JOIN messages q ON q.id=n.heard AND q.chat_id=n.chat_id
        JOIN chats c ON c.id=q.chat_id JOIN messages m ON m.id=n.message_id
        JOIN chats sender ON sender.id=m.chat_id AND sender.project_id=c.project_id
        WHERE h.kind='note' AND q.role='user'
    )
    SELECT * FROM owners WHERE (?3 IS NULL OR project=?3)
      AND (?4 IS NULL OR stamp>=?4) AND (?5 IS NULL OR stamp<?5)
    ORDER BY relevance, stamp DESC, source, chat";

// Search saved Crafts through the existing document index. Only the matching
// snippets cross the bridge. The screen still checks duplicate visibility.
const SAVED: &str = "
    SELECT 'creation', 'file/' || f.id, f.name, substr(snippet(catalog,1,'','','…',16),1,480),
      coalesce(f.changed_at,p.created_at) AS stamp, p.project_id, k.chat_id, NULL, catalog.rank
    FROM catalog JOIN catalog_ids i ON i.slot=catalog.rowid
    JOIN made_files k ON k.file_id=i.source JOIN files f ON f.id=k.file_id
    JOIN project_files p ON p.file_id=f.id
    WHERE catalog MATCH ?1 AND ?2='creation' AND i.kind='document' AND k.deleted=0
      AND (?3 IS NULL OR p.project_id=?3)
      AND (?4 IS NULL OR stamp>=?4) AND (?5 IS NULL OR stamp<?5)
    ORDER BY catalog.rank";

const LIMIT: usize = 40;

fn collect(db: &Connection, sql: &str, words: &str, scope: &Scope, out: &mut Vec<Hit>) -> Result<()> {
    let mut statement = db.prepare_cached(sql)?;
    let args = params![words, scope.kind, scope.project_id, scope.after, scope.before];
    // An interrupted replacement can leave another version in the database.
    // Only offer destinations on the path that opening the conversation will show.
    let mut active = db.prepare_cached("WITH RECURSIVE line(id) AS (
        SELECT head FROM chats WHERE id=?1
        UNION SELECT m.parent_id FROM line JOIN messages m ON m.id=line.id
        WHERE m.parent_id IS NOT NULL AND m.chat_id=?1)
        SELECT 1 FROM line WHERE id=?2 LIMIT 1")?;
    // A message search can have many matches near the start of the same
    // long conversation. Walk that line at most once more after its first hit.
    let mut history = db.prepare_cached("WITH RECURSIVE line(id) AS (
        SELECT head FROM chats WHERE id=?1 AND head IS NOT NULL
        UNION SELECT m.parent_id FROM line JOIN messages m ON m.id=line.id
        WHERE m.parent_id IS NOT NULL AND m.chat_id=?1)
        SELECT id FROM line")?;
    let mut previous = String::new();
    let mut path: Option<HashSet<String>> = None;
    let mut seen = HashSet::new();
    for row in statement.query_map(args, read)? {
        let hit = row?;
        if matches!(hit.kind.as_str(), "document" | "creation") && crate::agent::is_secret(&hit.title) { continue; }
        // Everything shows one result per conversation. Messages shows individual matches.
        let key = match (scope.kind.as_str(), hit.kind.as_str()) {
            ("all", "chat" | "message") => ("chat".to_owned(), hit.chat_id.clone().unwrap()),
            _ => (hit.kind.clone(), hit.id.clone()),
        };
        if seen.contains(&key) { continue; }
        if let (Some(chat), Some(message)) = (&hit.chat_id, &hit.message_id) {
            if previous != *chat {
                previous.clone_from(chat);
                path = None;
                if !active.exists([chat, message])? { continue; }
            } else {
                if path.is_none() {
                    path = Some(history.query_map([chat], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?);
                }
                if !path.as_ref().is_some_and(|ids| ids.contains(message)) { continue; }
            }
        }
        seen.insert(key);
        out.push(hit);
        if seen.len() == LIMIT { break; }
    }
    Ok(())
}

impl Store {
    /// Restore from the authoritative rows, including backups made before unified search.
    pub(crate) fn rebuild_search(&self) -> Result<()> {
        let mut connection = self.db();
        let db = connection.transaction()?;
        db.execute_batch("DELETE FROM words;
            INSERT INTO words(body,chat_id,message_id) SELECT title,id,'' FROM chats;
            INSERT INTO words(body,chat_id,message_id) SELECT body,chat_id,id FROM messages
                WHERE body<>'' AND state NOT IN ('waiting','running');
            DELETE FROM catalog_ids;
            DELETE FROM catalog;
            INSERT INTO catalog_ids(kind,source) SELECT 'project',id FROM projects;
            INSERT INTO catalog_ids(kind,source) SELECT 'document',id FROM document_text;
            INSERT INTO catalog_ids(kind,source) SELECT 'note',id FROM notes WHERE heard IS NOT NULL;")?;
        Ok(db.commit()?)
    }

    pub(crate) fn workspace(&self, text: &str, scope: Scope) -> Result<Page> {
        let mut connection = self.db();
        let db = connection.transaction()?;
        let revision = super::super::creations::revision(&db)?;
        let mut rows = vec![];
        if let Some(words) = query(text) {
            if scope.kind == "creation" {
                collect(&db, SAVED, &words, &scope, &mut rows)?;
            }
            if matches!(scope.kind.as_str(), "all" | "chat" | "message") {
                collect(&db, CONVERSATIONS, &words, &scope, &mut rows)?;
            }
            if matches!(scope.kind.as_str(), "all" | "document" | "project" | "note") {
                collect(&db, LIBRARY, &words, &scope, &mut rows)?;
            }
        }
        db.commit()?;
        rows.sort_by(|a, b| a.rank.total_cmp(&b.rank).then(b.updated_at.cmp(&a.updated_at)).then(a.id.cmp(&b.id)));
        Ok(Page { revision, rows })
    }
}

#[cfg(test)]
mod tests;
