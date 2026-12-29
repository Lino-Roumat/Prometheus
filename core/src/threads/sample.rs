//! Made-up projects, to see that the search finds what a question needs and adds nothing to the others. The questions
//! were written before the search was tuned. When one is changed for a better score, the score says nothing any more.

use super::find::{before, Passage};
use crate::chat::tokens;
use crate::models::{Model, Place};
use crate::store::{Finish, NewAnswer, NewChat, NewQuestion, ProjectChange, State, Store};

/// A conversation: its name, and what was asked and answered.
type Talk = (&'static str, &'static [(&'static str, &'static str)]);

pub struct Sample {
    pub talks: &'static [Talk],
    /// A question, and some words of what it needs.
    pub asked: &'static [(&'static str, &'static str)],
    pub other: &'static [&'static str],
}

pub const GAME: Sample = Sample {
    talks: &[
        ("Hero looks", &[("Character A is blue and Character B is red. How would you describe their look?", "They look like a small knight and a round wizard, both with big eyes."), ("How high should they jump?", "Two blocks is common in such games."), ("They jump two blocks high, and three with the boots.", "Noted: two blocks, and three with the boots.")]),
        ("World map", &[("The first world is a swamp and the second one is a frozen harbour.", "Nice contrast. The swamp can be dark, and the harbour bright."), ("Can you draw the map as a diagram?", "```mermaid\ngraph LR\nA[Swamp] --> B[Frozen harbour]\n```"), ("Every world has five levels and one secret level.", "Good, that makes six per world.")]),
        ("Boss fights", &[("The first boss is a giant crab called Morwen. She is weak against fire.", "Morwen could hide under her shell between attacks."), ("How many phases should she have?", "Two or three are usual."), ("Let's go with three phases, and she gets faster each time.", "Then the third phase should be short.")]),
        ("Sound", &[("The music should be chiptune at 140 bpm.", "That fits an old-school game."), ("I don't want any voice acting.", "Then short sounds can tell who speaks."), ("Which program can I use to make jump sounds?", "sfxr and ChipTone are free.")]),
        ("Money and shop", &[("Coins are called shells. A sword costs 50 shells and a shield costs 80.", "Then the first sword takes about one level."), ("The shopkeeper is an old turtle named Bruno.", "Bruno could speak very slowly."), ("Can you write what he says when you have no money?", "\"Come back... when your pockets... are heavier.\"")]),
        ("Controls", &[("Jump is the space bar, attack is X, and the arrow keys move.", "Clear and usual."), ("It also has to work with a gamepad.", "Then use the Gamepad API."), ("Write the code for the keyboard.", "```js\nconst keys = {}\naddEventListener('keydown', e => keys[e.code] = true)\n```")]),
        ("Story", &[("The hero wants to find her lost sister, who was taken by the storm.", "A strong reason to travel."), ("The ending is sad: the sister stays behind to calm the storm.", "That will stay with the player."), ("Write a first draft of the intro.", "The night the storm came, the lamps went out one by one.")]),
        ("Technical", &[("We use Phaser 3 and no TypeScript.", "Then plain modules are enough."), ("The game runs at 480 by 270 pixels, scaled up.", "Turn smoothing off so that the pixels stay sharp."), ("Save the progress in localStorage under the key tinyrpg.", "Fine for a small game.")]),
        ("Bug in the inventory", &[("The inventory shows the sword twice after loading.", "The list is probably filled again on load."), ("It still happens when I press F5.", "Clear the list before you fill it."), ("Thanks, it works now.", "Glad it does!")]),
        ("Enemies", &[("Slimes have 3 hearts and bats have 1.", "Good for a first world."), ("Slimes split into two when you hit them.", "Then give the small ones one heart."), ("How do I make the bat fly in a wave?", "Use a sine: y = start + Math.sin(t) * 20.")]),
    ],
    asked: &[
        ("What colors are Character A and Character B?", "Character A is blue"), ("How high can the characters jump?", "two blocks high"), ("What is the second world?", "frozen harbour"), ("How many levels are in a world?", "five levels"),
        ("What is the name of the first boss?", "Morwen"), ("What is Morwen weak against?", "fire"), ("How many phases does the boss fight have?", "three phases"), ("What style is the music?", "chiptune"),
        ("Do we have voice actors?", "voice acting"), ("How much does the shield cost?", "80"), ("Who runs the shop?", "Bruno"), ("Which key is attack?", "attack is X"), ("Which engine are we using?", "Phaser"),
        ("What resolution does the game have?", "480 by 270"), ("Where is the progress saved?", "localStorage"), ("How does the story end?", "The ending is sad"), ("Who is the hero looking for?", "lost sister"), ("How many hearts does a slime have?", "3 hearts"),
    ],
    other: &["hi", "Thanks!", "Write a poem about rain.", "What is the capital of Peru?", "Explain recursion simply.", "Translate good morning to Japanese.", "Make the button rounder.", "What's 17 times 23?"],
};

pub const NOVEL: Sample = Sample {
    talks: &[
        ("Personnages", &[("Le personnage principal s'appelle Élise, elle a 34 ans et elle est horlogère à Besançon.", "Une horlogère, cela donne un beau rapport au temps."), ("Son frère Marc est mort dans un accident de bateau en 1987.", "Ce deuil peut expliquer son silence."), ("Peux-tu écrire sa description ?", "Élise a les mains fines et le regard de ceux qui comptent les secondes.")]),
        ("Lieu et époque", &[("L'histoire se passe en 1996, surtout en hiver.", "L'hiver à Besançon apporte la neige et le froid de la citadelle."), ("La maison de la grand-mère est au bord du Doubs, avec des volets verts.", "Les volets verts peuvent revenir à la fin.")]),
        ("Style", &[("J'écris à la première personne et au présent.", "Cela rend le récit plus proche."), ("Les chapitres font environ 2000 mots.", "Un bon rythme pour un roman court."), ("Évite les adverbes et les métaphores trop longues.", "D'accord, des phrases simples.")]),
        ("Le secret", &[("Au chapitre 7, Élise découvre que Marc est vivant.", "Un beau retournement."), ("Il a changé de nom et vit à Trieste sous le nom de Paolo.", "Trieste, port et frontière, convient bien.")]),
        ("Titre", &[("Donne-moi dix idées de titre.", "1. L'heure fausse\n2. Le ressort\n3. Volets verts\n4. Une minute de silence"), ("J'aime bien L'heure fausse, on garde ça.", "Très bon choix.")]),
        ("Éditeurs", &[("Quels éditeurs acceptent les premiers romans ?", "Plusieurs maisons lisent les manuscrits envoyés par la poste ou en ligne."), ("Je veux envoyer le manuscrit avant le 15 mars.", "Alors prévoyez une relecture en février.")]),
    ],
    asked: &[
        ("Quel âge a Élise ?", "34 ans"), ("Quel est le métier d'Élise ?", "horlogère"), ("Comment est mort Marc ?", "accident de bateau"), ("En quelle année se passe l'histoire ?", "1996"), ("De quelle couleur sont les volets de la maison ?", "volets verts"),
        ("Écris le début du chapitre 7.", "Marc est vivant"), ("Quelle longueur pour les chapitres ?", "2000 mots"), ("Quel titre avons-nous choisi ?", "heure fausse"), ("Quand dois-je envoyer le manuscrit ?", "15 mars"), ("Où vit Marc maintenant ?", "Trieste"),
    ],
    other: &["Bonjour", "Merci beaucoup !", "Quelle est la capitale du Pérou ?", "Explique la photosynthèse simplement.", "Traduis bonjour en japonais.", "Combien font 17 fois 23 ?"],
};

pub const WORK: Sample = Sample {
    talks: &[
        ("Database choice", &[("Should we use Postgres or SQLite?", "For one server and few writes, SQLite is simpler. Postgres is better when several servers write."), ("We go with Postgres because two servers write at the same time.", "Good reason. Use a pool of connections."), ("The database runs on port 5433.", "Then set PGPORT.")]),
        ("Login", &[("Users sign in with a link by email, there are no passwords.", "Magic links are easy for people. Let each link work once."), ("A link is valid for 15 minutes.", "Fine. Store only its hash."), ("Why does the login page flash white?", "The theme is read after the first paint. Set it in the head.")]),
        ("Design", &[("The main colour is #0F766E and the font is Inter.", "A calm teal. Check the contrast on white."), ("Buttons have a radius of 6 pixels.", "I will use 6px everywhere."), ("Actually, make the main colour #1D4ED8 instead.", "Changed: the main colour is now #1D4ED8.")]),
        ("Pricing", &[("The starter plan costs 9 euros a month and the team plan 29.", "Clear steps."), ("There is a free trial of 14 days without a card.", "That lowers the barrier."), ("Customers can cancel at any time.", "Say so next to the price.")]),
        ("Deploy script", &[("Write a script that deploys to the server.", "```bash\nrsync -a dist/ web@example.com:/srv/app\nssh web@example.com systemctl restart app\n```"), ("Our releases go out every Tuesday at 10.", "Then freeze changes on Monday evening.")]),
        ("Slow report", &[("The monthly report takes 40 seconds.", "Look at the query plan first. An index on orders(created_at) may be missing."), ("With the index it takes 2 seconds now.", "Great improvement.")]),
        ("Team", &[("Nadia does the backend and Tom does the design.", "Then questions about the API go to Nadia."), ("Tom is away until January 12.", "I will keep design work for later.")]),
    ],
    asked: &[
        ("Which database did we choose and why?", "Postgres because two servers"), ("What port is the database on?", "5433"), ("How do users log in?", "link by email"), ("How long is a sign-in link valid?", "15 minutes"), ("What is our main colour?", "#1D4ED8"),
        ("How much is the team plan?", "29"), ("Do we have a free trial?", "14 days"), ("When do we release?", "Tuesday"), ("Who works on the backend?", "Nadia"), ("When is Tom back?", "January 12"), ("Write the pricing section of the website.", "starter plan costs 9"), ("How fast is the monthly report now?", "2 seconds"),
    ],
    other: &["Hello there", "ok thanks", "What is a closure in JavaScript?", "Write a haiku about autumn.", "Fix the typo in this sentence: I has a dog.", "How do I center a div?", "Who won the 1998 football world cup?"],
};

/// Written after the search was tuned on the others. The first run found 12 of 14 and added something to one of 6.
pub const HOME: Sample = Sample {
    talks: &[
        ("Kitchen plans", &[("The kitchen is 3.4 by 2.6 metres and has one window to the north.", "Then light fronts make it look bigger."), ("We want an induction hob and no gas.", "Check that the fuse box has a free three-phase slot."), ("What does a carpenter cost for a kitchen like that?", "Between 4000 and 9000 euros, depending on the wood.")]),
        ("Budget", &[("We can spend 18000 euros in total, and 3000 of that is kept for surprises.", "A reserve of a sixth is sensible."), ("The bank gives us the loan at 3.1 percent.", "Compare the total cost over ten years too.")]),
        ("Paint and floor", &[("Which white is warm but not yellow?", "Look for an off-white with a little grey in it."), ("The living room gets sage green walls, and the bedroom stays white.", "Sage goes well with oak."), ("Oak parquet for all rooms except the bathroom.", "Then tiles in the bathroom."), ("No, let's take dark blue for the living room after all.", "Dark blue works with good lamps.")]),
        ("Plumber", &[("Our plumber is called Ms Okafor, her number is on the fridge.", "Good to have somebody reliable."), ("She comes on Thursday at 8 to look at the pipes.", "Clear the space under the sink before that.")]),
        ("Trip in May", &[("We fly to Lisbon on May 4 and come back on the 11th.", "A good week for it, before the heat."), ("Emma can't eat gluten.", "Then look for places with rice dishes."), ("Find a hotel near the river.", "Look around Cais do Sodre.")]),
        ("Moving", &[("The move is on March 28 and we need a van for one day.", "Book it early, the end of the month is busy."), ("My brother and two friends help us carry.", "Order food for five.")]),
        ("Garden ideas", &[("There is a big old walnut tree we have to keep.", "Little grows under a walnut tree, ferns may."), ("We'd like a small pond for the frogs.", "Make one side shallow so that animals can climb out.")]),
    ],
    asked: &[
        ("How big is the kitchen?", "3.4 by 2.6"), ("Do we cook with gas?", "induction"), ("How much money can we spend?", "18000"), ("What interest do we pay on the loan?", "3.1 percent"), ("What color will the living room walls be?", "dark blue"),
        ("What floor goes in the bedroom?", "Oak parquet"), ("When does the plumber come?", "Thursday"), ("What's the plumber's name?", "Okafor"), ("When do we fly to Lisbon?", "May 4"), ("Suggest restaurants in Lisbon for us.", "gluten"),
        ("When is the move?", "March 28"), ("Who helps with carrying the boxes?", "My brother"), ("What do we need to keep in the garden?", "walnut"), ("Write a message to the plumber about the pipes.", "Thursday"),
    ],
    other: &["Good evening!", "Great, thank you", "What is the boiling point of ethanol?", "Give me three jokes.", "How do I sort a list in Python?", "Summarize the plot of Hamlet."],
};

pub struct World {
    pub store: Store,
    pub project: String,
    _folder: tempfile::TempDir,
}

pub fn model(place: Place) -> Model {
    serde_json::from_value(serde_json::json!({ "key": "a::b", "id": "b", "name": "B", "source": "a", "sourceName": "A", "place": place, "vision": false, "tools": true, "efforts": [], "top": null, "memory": null, "loaded": false, "free": true })).unwrap()
}

impl World {
    pub fn new(sample: &Sample) -> World {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("test.db")).unwrap();
        let project = store.new_project(&ProjectChange { name: Some("Sample".into()), ..ProjectChange::default() }).unwrap().id;
        let world = World { store, project, _folder: folder };
        for (title, talk) in sample.talks {
            world.talk(title, talk, Place::Local);
        }
        world
    }

    pub fn talk(&self, title: &str, talk: &[(&str, &str)], place: Place) -> String {
        let mut chat = String::new();
        for (asked, answered) in talk {
            let answer = self.ask(&mut chat, title, asked, place);
            self.store.finish(&answer, &Finish { state: State::Done, problem: None, body: answered, thinking: "", thinking_ms: None, total_ms: 1, usage: None }).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        chat
    }

    /// Asks in this chat, or in a new one when it has no id yet. Returns the answer.
    pub fn ask(&self, chat: &mut String, title: &str, question: &str, place: Place) -> String {
        let model = model(place);
        let (q, a) = (NewQuestion { body: question, ..NewQuestion::default() }, NewAnswer { model: &model, effort: "off", web: false });
        if !chat.is_empty() {
            return self.store.ask(chat, &q, &a).unwrap();
        }
        let (id, answer) = self.store.start_chat(&NewChat { title, project: Some(&self.project), ..NewChat::default() }, &q, &a).unwrap();
        *chat = id;
        answer
    }

    /// What goes along with a question in a new chat.
    pub fn along(&self, question: &str, place: Place) -> Vec<Passage> {
        let mut chat = String::new();
        let answer = self.ask(&mut chat, question, question, place);
        self.along_with(&chat, &answer, place)
    }

    pub fn along_with(&self, chat: &str, answer: &str, place: Place) -> Vec<Passage> {
        let history = self.store.messages_before(answer).unwrap();
        before(&self.store, &self.store.chat(chat).unwrap(), answer, &history, &model(place)).unwrap();
        super::find::again(&self.store, &self.store.message(answer).unwrap().spots, &self.project, place == Place::Cloud).unwrap()
    }
}

#[test]
fn most_questions_get_what_they_need_and_others_get_nothing() {
    for (name, sample, least) in [("game", GAME, 16), ("novel", NOVEL, 10), ("work", WORK, 12), ("home", HOME, 12)] {
        let (mut hits, mut cost, mut most, mut noise) = (0, 0, 0, 0);
        println!("== {name}");
        for (question, needs) in sample.asked {
            let found = World::new(&sample).along(question, Place::Local);
            let lines: Vec<String> = found.iter().map(|p| format!("{}: {}", p.said.title, p.words())).collect();
            let hit = lines.iter().any(|l| l.contains(needs));
            let took = tokens(&super::told::found(&found));
            (hits, cost, most) = (hits + usize::from(hit), cost + took, most.max(took));
            println!("{} {question} -> {lines:?}", if hit { "  " } else { "NO" });
        }
        for question in sample.other {
            let found = World::new(&sample).along(question, Place::Local);
            if !found.is_empty() {
                noise += 1;
                println!("NOISE {question} -> {:?}", found.iter().map(Passage::words).collect::<Vec<_>>());
            }
        }
        assert!(hits >= least && noise <= 1 && most < 200, "{name}: found {hits} of {}, {most} tokens at most, added something to {noise} others", sample.asked.len());
        println!("== {name}: found {hits} of {}, {} tokens on average, {most} at most, added something to {noise} of {} others", sample.asked.len(), cost / sample.asked.len() as u64, sample.other.len());
    }
}

const FACT: &str = "Character A is blue and Character B is red. How would you describe their look?";
const ASK: &str = "What colors are Character A and Character B?";

fn words(found: &[Passage]) -> Vec<String> {
    found.iter().map(Passage::words).collect()
}

#[test]
fn many_who_do_not_know_say_nothing() {
    let w = World::new(&Sample { talks: &[], asked: &[], other: &[] });
    w.talk("Heroes", &[(FACT, "Like a knight and a wizard.")], Place::Local);
    for _ in 0..6 {
        w.talk("Colors of Character A and Character B", &[(ASK, "I don't have any information about the colors of Character A and Character B. Can you tell me the colors of Character A and Character B?")], Place::Local);
    }
    assert_eq!(words(&w.along(ASK, Place::Local)), ["Character A is blue and Character B is red."]);
}

#[test]
fn the_newest_decision_comes_first_and_the_same_words_come_once() {
    let w = World::new(&Sample { talks: &[], asked: &[], other: &[] });
    for (title, said) in [("One", "Character A is blue."), ("Two", "Character A is blue."), ("Three", "Make Character A green instead.")] {
        w.talk(title, &[(said, "Done.")], Place::Local);
    }
    assert_eq!(words(&w.along("What color is Character A?", Place::Local)), ["Make Character A green instead."], "the old choice must not compete with the correction");
}

#[test]
fn secrets_and_code_stay_where_they_are() {
    let w = World::new(&Sample { talks: &[], asked: &[], other: &[] });
    w.talk("Weather", &[("The key of the weather service is 8f3a9c2b7d41e05566aa.", "Keep it out of the code."), ("Show the weather service.", "```js\nconst weather = 'the weather service is slow'\n```")], Place::Local);
    let found = words(&w.along("Where is the key of the weather service?", Place::Local));
    assert!(found.iter().all(|f| !f.contains("8f3a") && !f.contains("const")), "{found:?}");
}

#[test]
fn a_long_message_gives_only_the_part_that_fits() {
    let w = World::new(&Sample { talks: &[], asked: &[], other: &[] });
    let filler = "Every room has a door, a lamp and something odd in a corner. ".repeat(30);
    w.talk("Rooms", &[(&format!("{filler}The dungeon boss drops a silver key. {filler}"), "Noted.")], Place::Local);
    let endless = format!("a list of things {}and the lighthouse keeper sleeps in the cellar {}", "with more words and ".repeat(40), "with more words and ".repeat(40));
    w.talk("Endless", &[(&endless, "Noted.")], Place::Local);
    for (ask, needs) in [("What does the dungeon boss drop?", "silver key"), ("Where does the lighthouse keeper sleep?", "lighthouse keeper sleeps in the cellar")] {
        let found = words(&w.along(ask, Place::Local));
        assert!(found[0].contains(needs) && found[0].chars().count() <= 330, "{found:?}");
    }
}
