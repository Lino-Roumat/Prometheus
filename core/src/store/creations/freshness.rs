use crate::problem::Result;
use rusqlite::Connection;

/// The exact inventory revision is local to this open profile and rolled back
/// with writes. New connections cannot accidentally match a previous cache.
/// Streaming changes to unfinished answers cannot change a Craft yet.
pub(in crate::store) fn watch(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TEMP TABLE maker_revision (value INTEGER NOT NULL, session TEXT NOT NULL);")?;
    db.execute("INSERT INTO maker_revision VALUES (0, ?1)", [crate::store::new_id()])?;
    for table in ["chats", "projects", "creations", "links", "made_files", "project_files", "message_files"] {
        for event in ["INSERT", "UPDATE", "DELETE"] {
            db.execute_batch(&format!("CREATE TEMP TRIGGER makers_{table}_{event} AFTER {event} ON main.{table}
                BEGIN UPDATE maker_revision SET value = value + 1; END;"))?;
        }
    }
    db.execute_batch("CREATE TEMP TRIGGER makers_files_UPDATE AFTER UPDATE ON main.files WHEN
        EXISTS (SELECT 1 FROM main.made_files WHERE file_id = NEW.id) OR EXISTS (SELECT 1 FROM main.links WHERE file_id = NEW.id)
        BEGIN UPDATE maker_revision SET value = value + 1; END;
        CREATE TEMP TRIGGER makers_messages_INSERT AFTER INSERT ON main.messages
        BEGIN UPDATE maker_revision SET value = value + 1; END;
        CREATE TEMP TRIGGER makers_messages_DELETE AFTER DELETE ON main.messages
        BEGIN UPDATE maker_revision SET value = value + 1; END;
        CREATE TEMP TRIGGER makers_messages_UPDATE AFTER UPDATE OF id, chat_id, parent_id, copy_of, role, created_at, body, problem, state ON main.messages
        WHEN OLD.id IS NOT NEW.id OR OLD.chat_id IS NOT NEW.chat_id OR OLD.parent_id IS NOT NEW.parent_id OR OLD.copy_of IS NOT NEW.copy_of OR OLD.role IS NOT NEW.role OR OLD.created_at IS NOT NEW.created_at
            OR (OLD.role = 'assistant' AND OLD.state NOT IN ('waiting','running')) OR (NEW.role = 'assistant' AND NEW.state NOT IN ('waiting','running'))
        BEGIN UPDATE maker_revision SET value = value + 1; END;
        CREATE TEMP TRIGGER makers_steps_INSERT AFTER INSERT ON main.steps WHEN EXISTS (SELECT 1 FROM main.messages WHERE id = NEW.message_id AND state NOT IN ('waiting','running'))
        BEGIN UPDATE maker_revision SET value = value + 1; END;
        CREATE TEMP TRIGGER makers_steps_UPDATE AFTER UPDATE ON main.steps WHEN EXISTS (SELECT 1 FROM main.messages WHERE id IN (OLD.message_id, NEW.message_id) AND state NOT IN ('waiting','running'))
        BEGIN UPDATE maker_revision SET value = value + 1; END;
        CREATE TEMP TRIGGER makers_steps_DELETE AFTER DELETE ON main.steps WHEN EXISTS (SELECT 1 FROM main.messages WHERE id = OLD.message_id AND state NOT IN ('waiting','running'))
        BEGIN UPDATE maker_revision SET value = value + 1; END;")?;
    Ok(())
}

/// Also distinguish commits made through another connection.
pub(in crate::store) fn revision(db: &Connection) -> Result<String> {
    Ok(db.query_row("SELECT session || ':' || value || ':' || data_version FROM maker_revision, pragma_data_version",
        [], |r| r.get(0))?)
}

#[cfg(test)]
mod tests {
    use crate::store::Store;

    #[test]
    fn current_inventory_revision_tracks_visible_edits_not_streaming_tokens() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("revision.db");
        let store = Store::open(&path).unwrap();
        store.db().execute_batch("INSERT INTO chats(id,title,effort,created_at,updated_at,head) VALUES ('c','Room','off',1,1,'m');
            INSERT INTO messages(id,chat_id,role,body,state,created_at) VALUES ('m','c','assistant','~~~html','running',1);").unwrap();
        let initial = store.maker_revision().unwrap();
        store.db().execute_batch("UPDATE messages SET body='~~~html Page' WHERE id='m';
            INSERT INTO steps (id,message_id,position,round,tool,inputs,state,body_at,thinking_at) VALUES ('s','m',0,0,'show_app','{}','done',0,0);").unwrap();
        assert_eq!(store.maker_revision().unwrap(), initial);
        store.db().execute("UPDATE messages SET state='done' WHERE id='m'", []).unwrap();
        let done = store.maker_revision().unwrap();
        assert_ne!(done, initial);
        store.db().execute("UPDATE steps SET shown='{}' WHERE id='s'", []).unwrap();
        let changed = store.maker_revision().unwrap();
        assert_ne!(changed, done);
        store.db().execute_batch("BEGIN; UPDATE messages SET body='different' WHERE id='m'; ROLLBACK;").unwrap();
        assert_eq!(store.maker_revision().unwrap(), changed);
        store.db().execute("UPDATE messages SET body='different' WHERE id='m'", []).unwrap();
        assert_ne!(store.maker_revision().unwrap(), changed);
        let old = store.maker_revision().unwrap();
        drop(store);
        assert_ne!(Store::open(&path).unwrap().maker_revision().unwrap(), old);
    }

    #[test]
    fn project_model_inventory_skips_saved_file_pages_without_changing_chat_crafts() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("catalog.db")).unwrap();
        store.db().execute_batch("INSERT INTO projects(id,name,icon,colour,created_at,updated_at) VALUES ('p','Garden','cube','green',1,1);
            INSERT INTO chats(id,title,effort,created_at,updated_at,project_id,head) VALUES ('c','Room','off',1,1,'p','m'), ('outside','Outside','off',1,1,NULL,'o');
            INSERT INTO messages(id,chat_id,role,body,state,created_at) VALUES ('m','c','assistant','~~~html Page','done',1), ('o','outside','assistant','~~~html Outside','done',1);
            INSERT INTO files(id,name,kind,mime,text,size) VALUES ('f','saved.txt','text','text/plain','body',4);
            INSERT INTO project_files(project_id,file_id,created_at) VALUES ('p','f',1);
            INSERT INTO made_files(file_id,chat_id,local) VALUES ('f','c',1);
            INSERT INTO creations(id,chat_id,hidden) VALUES ('m/0','c',1);").unwrap();
        let headers = store.maker_page(0, Some("p"), true).unwrap();
        assert_eq!(headers.files.len(), 1);
        let full = store.maker_page(headers.next.unwrap(), Some("p"), true).unwrap();
        let model = store.chat_maker_page(0, "p").unwrap();
        assert_eq!(model.revision, store.maker_revision().unwrap());
        assert!(model.files.is_empty() && model.next.is_none());
        assert_eq!(serde_json::to_value(model.chats).unwrap(), serde_json::to_value(full.chats).unwrap());
        assert_eq!(model.marked, headers.marked);
    }
}
