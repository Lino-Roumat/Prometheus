use super::super::{daily, make, open_or_restore, KEEP_UPDATES};
use super::*;
use serde_json::json;

const SHORT: Duration = Duration::from_millis(300);

/// A profile where a project was made after the only copy.
struct Profile {
    root: tempfile::TempDir,
    copy: String,
}

impl Profile {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let p = Profile { root, copy: "prometheus-2026-03-01.db".into() };
        let (store, _) = p.open();
        store.set_setting("memory", &false.into()).unwrap();
        p.project("early");
        daily(&store, &p.dir(), "2026-03-01").unwrap();
        store.set_setting("memory", &true.into()).unwrap();
        p.project("late");
        p
    }
    fn dir(&self) -> PathBuf { self.root.path().join("copies") }
    fn file(&self) -> PathBuf { self.root.path().join("prometheus.db") }
    fn project(&self, id: &str) {
        Connection::open(self.file()).unwrap()
            .execute("INSERT INTO projects(id,name,icon,colour,created_at,updated_at) VALUES(?1,?1,'cube','green',1,1)", [id]).unwrap();
    }
    fn ready(&self, name: &str) -> Result<()> { get_ready(self.root.path(), &self.dir(), name) }
    /// What a start does.
    fn open(&self) -> (Store, Option<Problem>) {
        let went = finish_within(self.root.path(), &self.dir(), SHORT);
        let (store, notice) = open_or_restore(&self.file(), &self.dir()).unwrap();
        (store, notice.or(went))
    }
    fn left(&self) -> Vec<PathBuf> { copies(&self.dir()).into_iter().filter(|p| inspect::left(p)).collect() }
    fn projects(&self, store: &Store) -> Vec<String> {
        let mut all = store.project_ids().unwrap();
        all.sort();
        all
    }
}

fn name(path: &Path) -> String { path.file_name().unwrap().to_string_lossy().into() }

#[test]
fn goes_back_to_an_older_copy_and_returns_to_today() {
    let p = Profile::new();
    let original = fs::read(p.dir().join(&p.copy)).unwrap();
    p.ready(&p.copy).unwrap();
    // nothing changes before the next start
    assert!(p.left().is_empty());
    let (store, notice) = p.open();
    assert_eq!(notice, Some(Problem::new("went_back").detail(p.copy.clone())));
    assert_eq!(p.projects(&store), ["early"]);
    assert_eq!(store.setting("memory").unwrap(), Some(false.into()));
    assert_eq!(fs::read(p.dir().join(&p.copy)).unwrap(), original, "the copy itself stays");
    assert!(!waiting(p.root.path()).exists());
    drop(store);
    assert_eq!(p.open().1, None, "it happens once");

    let today = p.left();
    assert_eq!(today.len(), 1);
    p.ready(&name(&today[0])).unwrap();
    let (store, notice) = p.open();
    assert_eq!(notice.unwrap().code, "went_back");
    assert_eq!(p.projects(&store), ["early", "late"]);
    assert_eq!(store.setting("memory").unwrap(), Some(true.into()));
    // the ways back are never pushed out by other copies
    for n in 1..=5 { make(&store, &p.dir(), &format!("2026-03-02T{n}")).unwrap(); }
    assert_eq!(p.left().len(), 2);
    assert_eq!(copies(&p.dir()).len(), 1 + 2 + KEEP_UPDATES);
    drop(store);
    let mut beside: Vec<String> = fs::read_dir(p.root.path()).unwrap().flatten().map(|e| name(&e.path())).collect();
    beside.sort();
    assert_eq!(beside, ["copies", "prometheus.db"]);
}

#[test]
fn a_copy_that_is_no_good_is_refused_before_anything_changes() {
    let p = Profile::new();
    let bad = "prometheus-2026-03-02.db";
    fs::write(p.dir().join(bad), "bad").unwrap();
    let newer = "prometheus-2026-03-03.db";
    Connection::open(p.dir().join(newer)).unwrap().execute_batch("PRAGMA user_version=999").unwrap();
    for (name, code) in [(bad, "damaged"), (newer, "newer_data"), ("../prometheus.db", "copy_unavailable"), ("prometheus-2020-01-01.db", "copy_unavailable")] {
        assert_eq!(p.ready(name).unwrap_err().code, code);
    }
    let (store, notice) = p.open();
    assert_eq!(notice, None);
    assert_eq!(p.projects(&store), ["early", "late"]);
    assert!(p.left().is_empty());
}

#[test]
fn a_start_that_can_not_go_back_opens_what_was_there() {
    let p = Profile::new();
    // the prepared file got damaged on the disk
    p.ready(&p.copy).unwrap();
    fs::write(waiting(p.root.path()).join(&p.copy), "bad").unwrap();
    let (store, notice) = p.open();
    assert_eq!(notice, Some(Problem::new("go_back_failed").detail(p.copy.clone())));
    assert_eq!(p.projects(&store), ["early", "late"]);
    assert!(p.left().is_empty());
    // the app that just closed never lets go: `store` still has the data open, and wrote to it
    p.ready(&p.copy).unwrap();
    store.set_setting("theme", &json!("dark")).unwrap();
    let busy = Connection::open(p.file()).unwrap();
    busy.execute_batch("BEGIN; SELECT * FROM settings").unwrap();
    assert_eq!(finish_within(p.root.path(), &p.dir(), SHORT).unwrap().code, "go_back_failed");
    drop((busy, store));
    let (store, notice) = p.open();
    assert_eq!(notice, None, "it is not tried again");
    assert_eq!(p.projects(&store), ["early", "late"]);
    assert_eq!(store.setting("theme").unwrap(), Some(json!("dark")));
}

#[test]
fn a_start_waits_for_the_app_that_just_closed() {
    let p = Profile::new();
    let (closing, _) = p.open();
    p.ready(&p.copy).unwrap();
    closing.set_setting("theme", &json!("dark")).unwrap();
    let gone = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        drop(closing);
    });
    assert_eq!(finish(p.root.path(), &p.dir()).unwrap().code, "went_back");
    gone.join().unwrap();
    let last = Store::look(&p.left()[0]).unwrap();
    assert_eq!(last.setting("theme").unwrap(), Some(json!("dark")), "what was saved last is kept too");
}

#[test]
fn a_start_cut_off_halfway_is_finished_by_the_next_one() {
    let p = Profile::new();
    p.ready(&p.copy).unwrap();
    drop(Store::open(&p.file()).unwrap());
    fs::rename(p.file(), p.dir().join("prometheus-2026-03-04T1772600000000-back.db")).unwrap();
    let (store, notice) = p.open();
    assert_eq!(notice.unwrap().code, "went_back");
    assert_eq!(p.projects(&store), ["early"]);
    assert_eq!(p.left().len(), 1);
}

#[test]
fn a_copy_made_before_an_update_brings_the_words_but_not_the_update() {
    let p = Profile::new();
    let (store, _) = p.open();
    store.set_setting("back", &json!({"from":"1.0.0", "chat":"c", "words":{"new":"Not sent yet"}})).unwrap();
    make(&store, &p.dir(), "2026-03-05T1772700000000").unwrap();
    drop(store);
    p.ready("prometheus-2026-03-05T1772700000000.db").unwrap();
    let (store, _) = p.open();
    assert_eq!(store.setting("back").unwrap(), Some(json!({"chat":"c", "words":{"new":"Not sent yet"}})));
}
