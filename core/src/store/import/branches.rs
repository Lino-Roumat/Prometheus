//! Restore branch relationships only after every imported message exists.
//! Both ends must come from this archive, even when importing into a populated profile.
use super::{invalid, Export, Message};
use crate::problem::Result;
use rusqlite::Connection;
use std::collections::{BTreeMap, HashMap, HashSet};

pub(super) fn restore(db: &Connection, data: &Export, messages: &BTreeMap<&str, &Message>) -> Result<()> {
    let chats: BTreeMap<_, _> = data.chats.iter().map(|h| (h.chat.id.as_str(), h)).collect();
    // Old ZIPs only say "copied". Index the parents once and use a match only
    // when it is unique. An original can have been edited or deleted by now.
    let parents: HashSet<_> = data.chats.iter().filter_map(|h| h.chat.branch_of.as_deref()).collect();
    let mut legacy = HashMap::new();
    let mut done = HashSet::new();
    let mut branch = db.prepare("UPDATE chats SET branch_of=? WHERE id=?")?;
    let mut copy = db.prepare("UPDATE messages SET copy_of=? WHERE id=?")?;
    let mut count = 0;
    for &id in chats.keys() {
        // Visit parents first without recursion, refusing missing parents and cycles.
        if done.contains(id) { continue; }
        let mut path = vec![];
        let mut visiting = HashSet::new();
        let mut next = Some(id);
        while let Some(here) = next {
            if done.contains(here) { break; }
            if !visiting.insert(here) { return Err(invalid()); }
            let h = chats.get(here).ok_or_else(invalid)?;
            path.push(*h);
            next = h.chat.branch_of.as_deref();
        }
        for h in path.into_iter().rev() {
            done.insert(h.chat.id.as_str());
            let parent = h.chat.branch_of.as_deref();
            if let Some(p) = parent { branch.execute([p, &h.chat.id])?; }
            for m in &h.messages {
                if let Some(copies) = &data.copies {
                    if !m.copied { continue; }
                    let source = copies.get(&m.id).ok_or_else(invalid)?;
                    let original = messages.get(source.as_str()).ok_or_else(invalid)?;
                    if original.copied || original.chat_id == m.chat_id || original.role != m.role || original.created_at != m.created_at {
                        return Err(invalid());
                    }
                    copy.execute([source, &m.id])?;
                    count += 1;
                } else {
                    let key = |chat| (chat, m.created_at, m.role.as_str(), m.body.as_str());
                    let source = parent.filter(|_| m.copied).and_then(|p| legacy.get(&key(p)).copied().flatten());
                    if let Some(id) = source { copy.execute([id, &m.id])?; }
                    if parents.contains(h.chat.id.as_str()) {
                        legacy.entry(key(h.chat.id.as_str())).and_modify(|v| *v = None).or_insert(Some(source.unwrap_or(&m.id)));
                    }
                }
            }
        }
    }
    if let Some(copies) = &data.copies {
        if copies.len() != count { return Err(invalid()); }
    }
    Ok(())
}
