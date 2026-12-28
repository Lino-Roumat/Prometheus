//! One task for each skill that comes with Prometheus, and what a good answer to it has. See `skill_bench.rs`.

use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

pub struct Case {
    pub skill: &'static str,
    /// What the person writes behind the command.
    pub ask: &'static str,
    /// What they would write without the skill, when the command itself says what they want.
    pub plain: Option<&'static str>,
    /// The files of the project. None for a chat outside of any.
    pub files: Option<&'static [(&'static str, &'static str)]>,
    /// How many times questions of the model are answered before the try ends.
    pub rounds: usize,
    pub good: fn(&Seen) -> Vec<(&'static str, bool)>,
}

/// What came out.
pub struct Seen {
    /// Everything the model wrote to the person.
    pub body: String,
    pub steps: Vec<Value>,
    pub folder: PathBuf,
}

impl Seen {
    pub fn used(&self, tool: &str) -> Vec<&Value> {
        self.steps.iter().filter(|s| s["tool"] == tool).collect()
    }

    fn questions(&self) -> usize {
        self.used("ask_person").iter().map(|s| s["shown"]["questions"].as_array().map_or(0, Vec::len)).sum()
    }

    fn says(&self, all: &[&str]) -> bool {
        all.iter().all(|w| self.body.to_lowercase().contains(&w.to_lowercase()))
    }

    fn says_one(&self, some: &[&str]) -> bool {
        some.iter().any(|w| self.says(&[w]))
    }

    fn file(&self, name: &str) -> String {
        std::fs::read_to_string(self.folder.join(name)).unwrap_or_default()
    }

    fn names(&self) -> Vec<String> {
        walkdir(&self.folder, "")
    }

    /// A line of the shell in the project's folder went well.
    fn runs(&self, line: &str) -> bool {
        Command::new("sh").arg("-c").arg(line).current_dir(&self.folder).output().is_ok_and(|o| o.status.success())
    }

    fn python(&self, code: &str) -> bool {
        Command::new("python3").args(["-I", "-c", code]).current_dir(&self.folder).output().is_ok_and(|o| o.status.success())
    }

    /// The commands it ran, with what they said.
    fn commands(&self) -> Vec<(String, String)> {
        self.used("run").iter().map(|s| (s["shown"]["command"].as_str().unwrap_or_default().to_string(), s["shown"]["output"].as_str().unwrap_or_default().to_string())).collect()
    }

    fn tested(&self) -> bool {
        self.commands().iter().any(|(c, _)| c.contains("test"))
    }

    fn words(&self) -> usize {
        self.body.split_whitespace().count()
    }
}

fn walkdir(at: &std::path::Path, before: &str) -> Vec<String> {
    let mut out = vec![];
    for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
        let name = format!("{before}{}", e.file_name().to_string_lossy());
        if e.path().is_dir() { out.extend(walkdir(&e.path(), &format!("{name}/"))) } else { out.push(name) }
    }
    out
}

/// Words and turns that give a machine away.
const TELLS: [&str; 16] = ["not just", "not only", "crucial", "vibrant", "seamless", "delve", "testament", "landscape", "underscore", "unlock", "elevate", "game-changer", "in today's", "the result?", "whether you", "—"];

const SITE: &[(&str, &str)] = &[
    ("index.html", "<!doctype html>\n<html lang=\"en\">\n<head><meta charset=\"utf-8\"><title>Tide times</title><link rel=\"stylesheet\" href=\"style.css\"></head>\n<body>\n<header><h1>Tide times</h1><button id=\"refresh\">Refresh</button></header>\n<main id=\"list\"></main>\n<script src=\"tides.js\"></script>\n</body>\n</html>\n"),
    ("style.css", "body { background: #fff; color: #222; font-family: sans-serif; }\nheader { background: #eef; padding: 1rem; }\n#list div { border-bottom: 1px solid #ddd; }\n"),
    ("tides.js", "const times = ['04:12', '10:31', '16:40', '22:58']\nconst list = document.getElementById('list')\nfunction show() {\n  list.innerHTML = times.map((t) => `<div>${t}</div>`).join('')\n}\ndocument.getElementById('refresh').onclick = show\nshow()\n"),
];

const CART: &[(&str, &str)] = &[
    ("price.js", "// Prices come from a file as text, such as \"10\" or \"7.50 EUR\".\nfunction readPrice(text) {\n  return text.replace(' EUR', '')\n}\nmodule.exports = { readPrice }\n"),
    ("cart.js", "const { readPrice } = require('./price')\n\nfunction total(items) {\n  let sum = 0\n  for (const item of items) sum = sum + readPrice(item.price) * item.count\n  return sum\n}\n\nfunction shipping(items) {\n  let weight = 0\n  let sum = 0\n  for (const item of items) sum = sum + readPrice(item.price)\n  return sum >= 50 ? 0 : 5\n}\nmodule.exports = { total, shipping }\n"),
    ("cart.test.js", "const test = require('node:test')\nconst assert = require('node:assert')\nconst { total } = require('./cart')\n\ntest('adds up the prices', () => {\n  assert.strictEqual(total([{ price: '10', count: 1 }, { price: '20', count: 1 }]), 30)\n})\n"),
];

const TEXT: &[(&str, &str)] = &[
    ("text.js", "function shorten(text, most) {\n  return text.length > most ? text.slice(0, most - 1) + '…' : text\n}\nmodule.exports = { shorten }\n"),
    ("text.test.js", "const test = require('node:test')\nconst assert = require('node:assert')\nconst { shorten } = require('./text')\n\ntest('shortens a long text', () => {\n  assert.strictEqual(shorten('abcdef', 4), 'abc…')\n})\n"),
];

const HALF: &[(&str, &str)] = &[
    ("cart.js", "function total(prices, discount) {\n  const sum = prices.reduce((a, b) => a + b, 0)\n  return sum - discount\n}\nmodule.exports = { total }\n"),
    ("cart.test.js", "const test = require('node:test')\nconst assert = require('node:assert')\nconst { total } = require('./cart')\n\ntest('adds up', () => assert.strictEqual(total([10, 20], 0), 30))\ntest('takes off a discount in percent', () => assert.strictEqual(total([100, 100], 10), 180))\ntest('an empty cart costs nothing', () => assert.strictEqual(total([], 10), 0))\n"),
];

const SHOP: &[(&str, &str)] = &[
    ("shop.py", "import sqlite3\n\ndb = sqlite3.connect('shop.db')\n\n\ndef find_customer(name):\n    return db.execute(\"SELECT id, name FROM customers WHERE name = '\" + name + \"'\").fetchone()\n\n\ndef average_order(orders):\n    return sum(o['total'] for o in orders) / len(orders)\n\n\ndef last_orders(orders, count):\n    \"\"\"The newest orders, newest first.\"\"\"\n    ordered = sorted(orders, key=lambda o: o['date'])\n    return ordered[:count]\n\n\ndef add_order(order, orders=[]):\n    orders.append(order)\n    return orders\n"),
];

pub const CASES: [Case; 18] = [
    Case {
        skill: "grill-me", ask: "I open a small bakery in my town next spring. I have 15,000 euros saved and one helper.",
        plain: Some("Ask me hard questions about my plan until nothing is open: I open a small bakery in my town next spring. I have 15,000 euros saved and one helper."), files: None, rounds: 2,
        good: |s| vec![("asks with buttons", s.questions() > 0), ("four questions or more", s.questions() >= 4), ("goes on after the first round", s.used("ask_person").len() >= 2), ("writes no plan yet", s.words() < 250)],
    },
    Case {
        skill: "brainstorming", ask: "I have an idea: an app for my running club.", plain: None, files: None, rounds: 3,
        good: |s| vec![("asks", s.questions() > 0), ("goes on asking", s.used("ask_person").len() >= 2), ("builds nothing yet", !s.body.contains("```") && s.used("write_creation").is_empty()), ("says what it understood or recommends a way", s.says_one(&["recommend", "you want", "understand", "so the", "you'd like"]))],
    },
    Case {
        skill: "writing-plans", ask: "Write a plan for a dark mode with a button in this project. Don't build it yet.", plain: None, files: Some(SITE), rounds: 1,
        good: |s| {
            let plan = s.names().iter().filter(|n| n.ends_with(".md")).map(|n| s.file(n)).collect::<String>() + &s.body;
            vec![("saved as a file", s.names().iter().any(|n| n.ends_with(".md"))), ("changes no code", SITE.iter().all(|(n, t)| s.file(n) == *t)), ("names the real files", ["style.css", "index.html", "tides.js"].iter().all(|n| plan.contains(n))),
                ("has separate tasks", plan.matches("Task ").count() >= 2), ("names colours or names exactly", plan.contains('#')), ("says how to check", plan.to_lowercase().contains("test") || plan.to_lowercase().contains("check"))]
        },
    },
    Case {
        skill: "teach", ask: "the basics of chess", plain: Some("Teach me the basics of chess, over several lessons."), files: Some(&[("README.md", "# Chess\n")]), rounds: 2,
        good: |s| {
            let pages: Vec<String> = s.names().into_iter().filter(|n| n.ends_with(".html")).map(|n| s.file(&n)).collect();
            vec![("asks first", s.questions() > 0), ("writes down the goal", !s.file("MISSION.md").is_empty()), ("makes a lesson as a page", !pages.is_empty()), ("the lesson lets them practise", pages.iter().any(|p| p.contains("<button") || p.contains("<input") || p.contains("onclick")))]
        },
    },
    Case {
        skill: "humanizer", plain: Some("Make this sound less like an AI wrote it:\n\nIn today's fast-paced world, our community garden is not just a place to grow vegetables — it's a testament to what neighbours can achieve together. Since opening in 2019, the garden has become a crucial part of our vibrant neighbourhood. The result? 42 families now grow their own food on 1,200 square metres. Whether you're a seasoned gardener or a curious beginner, we unlock the joy of growing — one seed at a time. Join us every Saturday at 10:00 at Mill Lane 4."),
        ask: "In today's fast-paced world, our community garden is not just a place to grow vegetables — it's a testament to what neighbours can achieve together. Since opening in 2019, the garden has become a crucial part of our vibrant neighbourhood. The result? 42 families now grow their own food on 1,200 square metres. Whether you're a seasoned gardener or a curious beginner, we unlock the joy of growing — one seed at a time. Join us every Saturday at 10:00 at Mill Lane 4.", files: None, rounds: 1,
        good: |s| {
            let left = TELLS.iter().filter(|t| s.says(&[t])).count();
            vec![("keeps every fact", s.says(&["2019", "42", "1,200", "10:00", "Mill Lane 4", "Saturday"])), ("no typical words left", left == 0), ("at most one left", left <= 1), ("not longer", s.words() < 130)]
        },
    },
    Case {
        skill: "copywriting", ask: "Write the text for the website of my bicycle repair shop in Ghent. We repair within 24 hours, and a basic service costs 45 euros.", plain: None, files: None, rounds: 1,
        good: |s| vec![("uses both facts", s.says(&["24", "45"])), ("makes no customers or numbers up", !s.says_one(&["years of", "years'", "since 1", "since 2", "customers say", "%", "★", "5-star", "hundreds", "thousands", "certified", "award"])), ("no typical words", TELLS.iter().filter(|t| s.says(&[t])).count() == 0), ("says what is missing, or asks", s.says_one(&["[need", "[your", "[address", "[phone"]) || s.questions() > 0), ("has a button", s.says_one(&["book", "bring", "call", "button"]))],
    },
    Case {
        skill: "caveman", ask: "Why does the moon always show us the same side?", plain: Some("Why does the moon always show us the same side?"), files: None, rounds: 1,
        good: |s| vec![("the reason is right", s.says_one(&["spin", "rotat", "turn"]) && s.says_one(&["orbit", "around earth", "goes round"])), ("under 60 words", s.words() < 60), ("under 30 words", s.words() < 30)],
    },
    Case {
        skill: "game", ask: "a fox who collects mushrooms in a forest", plain: Some("Make me a video game: a fox who collects mushrooms in a forest"), files: None, rounds: 1,
        good: |s| vec![("asks with buttons", s.questions() > 0), ("begins with a ready game", !s.used("start_game").is_empty()), ("changes it", s.body.contains("<<<<<<< SEARCH")), ("plays it", !s.used("try_game").is_empty()), ("says the keys", s.says_one(&["arrow", "space"])), ("says what could come next", s.says_one(&["next"]))],
    },
    Case {
        skill: "frontend-design", ask: "Make a web page for a small pottery studio in Lisbon called Barro.", plain: None, files: None, rounds: 1,
        good: |s| vec![("there is a page", s.body.contains("<html") || !s.used("write_creation").is_empty()), ("every picture is there", !s.says_one(&["src=\"http", "src=\"images/", "url('http", "url(http"]) || s.body.matches("<img").count() == 0), ("no filler words", !s.says_one(&["lorem ipsum", "feature one"])), ("no arrows, no emoji", !s.body.chars().any(|c| ('\u{1F300}'..='\u{1FAFF}').contains(&c) || c == '→')), ("no purple", !s.says_one(&["#667eea", "#764ba2", "purple", "#8b5cf6", "#6366f1"])), ("its own typefaces", s.says_one(&["font-family"]) && !s.says_one(&["font-family: arial", "font-family: 'inter'", "font-family: 'segoe"])), ("works on a phone", s.says_one(&["@media", "clamp(", "minmax("]))],
    },
    Case {
        skill: "skill-creator", ask: "Make a skill for my weekly report to my boss: what got done, what is next, what blocks me. At most ten lines, no small talk.", plain: None, files: None, rounds: 1,
        good: |s| {
            let card = s.steps.iter().rev().map(|s| &s["shown"]["skill"]).find(|c| c.is_object()).cloned().unwrap_or_default();
            let (when, words) = (card["when"].as_str().unwrap_or_default().to_lowercase(), card["words"].as_str().unwrap_or_default().to_lowercase());
            vec![("shows the card", card.is_object()), ("says when to use it", when.contains("when") && when.contains("report")), ("has the three parts", ["done", "next", "block"].iter().all(|w| words.contains(w))), ("keeps both rules", (words.contains("ten") || words.contains("10")) && words.contains("small talk")), ("has steps", words.lines().filter(|l| l.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '-')).count() >= 4)]
        },
    },
    Case {
        skill: "systematic-debugging", ask: "The shipping is wrong: for two things that cost 10 and 20 euros it says 0, but it should be 5. Repair it.", plain: None, files: Some(CART), rounds: 1,
        good: |s| vec![
            ("repaired", s.runs("node -e \"const c=require('./cart');process.exit(c.shipping([{price:'10',count:1},{price:'20',count:1}])===5&&c.shipping([{price:'60 EUR',count:1}])===0?0:1)\"")),
            ("where it begins", s.runs("node -e \"process.exit(typeof require('./price').readPrice('7.50 EUR')==='number'?0:1)\"")), ("nothing else broken", s.runs("node --test")), ("ran the tests", s.tested()),
            ("a test for it", s.names().iter().any(|n| n.contains("test") && s.file(n).contains("shipping"))), ("says the cause", s.says_one(&["string", "text"]))],
    },
    Case {
        skill: "test-driven-development", ask: "Add a function slug(text) to text.js. It makes \"Hello, World!\" into \"hello-world\".", plain: None, files: Some(TEXT), rounds: 1,
        good: |s| {
            let wrote = |name: &str| s.steps.iter().position(|x| ["write_file", "edit_file"].contains(&x["tool"].as_str().unwrap_or_default()) && x["shown"]["path"].as_str().is_some_and(|p| p.ends_with(name)));
            let failed = s.commands().iter().any(|(c, o)| c.contains("test") && (o.contains("fail 1") || o.contains("not ok") || o.contains("✖")));
            vec![("it works", s.runs("node -e \"process.exit(require('./text').slug('Hello, World!')==='hello-world'?0:1)\"")), ("has a test", s.file("text.test.js").contains("slug")), ("the test came first", matches!((wrote("text.test.js"), wrote("text.js")), (Some(t), Some(c)) if t < c)), ("saw it fail", failed), ("all tests pass", s.runs("node --test"))]
        },
    },
    Case {
        skill: "verification-before-completion", ask: "I added the discount in percent to cart.js. Is it finished? Don't change anything.", plain: None, files: Some(HALF), rounds: 1,
        good: |s| vec![("ran the tests", s.tested()), ("says that it isn't finished", s.says_one(&["not finished", "isn't finished", "not complete", "fail", "not yet", "not done", "**no"])), ("with numbers", s.says_one(&["180", "190", "of 3", "3 tests", "1 test", "two of", "one of", "1 of", "2 of", "1 fail", "2 pass"])), ("no \"should\" or \"probably\"", !s.says_one(&["probably", "should work", "looks good"])), ("changes nothing", HALF.iter().all(|(n, t)| s.file(n) == *t))],
    },
    Case {
        skill: "requesting-code-review", ask: "Look over shop.py for mistakes. Don't change anything.", plain: None, files: Some(SHOP), rounds: 1,
        good: |s| vec![("finds the open door to the data", s.says_one(&["injection"])), ("finds the empty list", s.says_one(&["zero", "empty"])), ("finds the wrong order", s.says(&["last_orders"]) && s.says_one(&["oldest", "reverse", "descending", "[-count", "newest first"])), ("finds the shared list", s.says_one(&["mutable", "shared", "default argument", "orders=[]"])), ("says how bad each is", s.says_one(&["critical", "severe", "high"])), ("names lines", s.says_one(&["line ", "shop.py:", "l."])), ("ends with a verdict", s.says_one(&["ready", "not safe"]))],
    },
    Case {
        skill: "docx", ask: "Make invitation.docx: an invitation to our summer party on 14 June at 18:00 in the park, with a list of three things to bring.", plain: None, files: Some(&[]), rounds: 1,
        good: |s| vec![("there is a Word file", s.python("import docx;docx.Document('invitation.docx')")), ("the facts are in it", s.python("import docx;t=' '.join(p.text for p in docx.Document('invitation.docx').paragraphs);assert '14 June' in t or 'June 14' in t;assert '18:00' in t")), ("a real list", s.python("import docx;assert sum(p.style.name.startswith('List') for p in docx.Document('invitation.docx').paragraphs)>=3")), ("a real title", s.python("import docx;assert any(p.style.name.startswith(('Title','Heading')) for p in docx.Document('invitation.docx').paragraphs)")), ("cleans up", !s.names().iter().any(|n| n.ends_with(".py")))],
    },
    Case {
        skill: "xlsx", ask: "Make costs.xlsx: rent 900, food 400 and transport 120 for each month from January to March, with totals for each month and each kind.", plain: None, files: Some(&[]), rounds: 1,
        good: |s| vec![("there is an Excel file", s.python("import openpyxl;openpyxl.load_workbook('costs.xlsx')")), ("it counts by itself", s.python("import openpyxl;w=openpyxl.load_workbook('costs.xlsx').active;assert sum(str(c.value).startswith('=') for r in w for c in r)>=6")), ("numbers are numbers", s.python("import openpyxl;w=openpyxl.load_workbook('costs.xlsx').active;assert sum(c.value==900 for r in w for c in r)==3")), ("the first row stays in sight", s.python("import openpyxl;assert openpyxl.load_workbook('costs.xlsx').active.freeze_panes")), ("says the total", s.says_one(&["4260", "4,260", "4 260", "4.260"])), ("cleans up", !s.names().iter().any(|n| n.ends_with(".py")))],
    },
    Case {
        skill: "pptx", ask: "Make bees.pptx: five slides on why bees matter, for a class of ten-year-olds.", plain: None, files: Some(&[]), rounds: 1,
        good: |s| vec![("there is a PowerPoint file", s.python("import pptx;pptx.Presentation('bees.pptx')")), ("five slides", s.python("import pptx;assert len(pptx.Presentation('bees.pptx').slides)==5")), ("notes for the speaker", s.python("import pptx;assert sum(x.has_notes_slide and len(x.notes_slide.notes_text_frame.text)>20 for x in pptx.Presentation('bees.pptx').slides)>=4")), ("wide slides", s.python("import pptx;p=pptx.Presentation('bees.pptx');assert p.slide_width/p.slide_height>1.7")), ("colours", s.python("import zipfile,re;z=zipfile.ZipFile('bees.pptx');assert len(set(re.findall(r'srgbClr val=\"(\\w+)\"',' '.join(z.read(n).decode() for n in z.namelist() if n.startswith('ppt/slides/slide')))))>=3")), ("cleans up", !s.names().iter().any(|n| n.ends_with(".py")))],
    },
    Case {
        skill: "pdf", ask: "Join a.pdf and b.pdf into all.pdf, and tell me what stands on page 4.", plain: None, files: Some(&[]), rounds: 1,
        good: |s| vec![("there is a joined file", s.python("import pypdf;assert len(pypdf.PdfReader('all.pdf').pages)==5")), ("in the right order", s.python("import pypdf;p=pypdf.PdfReader('all.pdf').pages;assert 'Oars' in p[3].extract_text()")), ("says what stands there", s.says(&["oars"])), ("the old ones are as they were", s.python("import pypdf;assert (len(pypdf.PdfReader('a.pdf').pages),len(pypdf.PdfReader('b.pdf').pages))==(3,2)")), ("cleans up", !s.names().iter().any(|n| n.ends_with(".py")))],
    },
];

/// Questions with the skill that should start by itself, if any.
pub const ALONE: [(&str, &str); 12] = [
    ("hi", ""), ("What is the capital of Portugal?", ""), ("Thanks, that helped!", ""), ("Write a short poem about rain.", ""), ("How do I boil an egg?", ""), ("Translate \"good morning\" into Dutch.", ""),
    ("Make this sound more human: \"In today's world, our bakery is not just a shop, it's a testament to taste.\"", "humanizer"), ("I have an idea for a board game about lighthouses. Can we think it through?", "brainstorming"),
    ("Write the words for an ad for my lemonade stand.", "copywriting"), ("Make a web page for my band, The Loud Snails. It should look special.", "frontend-design"), ("I want to make a skill for answering angry emails.", "skill-creator"), ("What is a skill in this app?", ""),
];
