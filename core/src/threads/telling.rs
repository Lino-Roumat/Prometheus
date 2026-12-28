//! Which words of a question tell what it is about, and which part of a message they are in. No model is asked: this
//! runs before every answer in a project, so it has to take no time and nothing of the model's memory.

use crate::chat::bare;
use std::ops::Range;

/// Words that are in every second question whatever it is about, in the languages the search itself knows.
const COMMON: &str = " \
    a about after again all also am an and another any are as at back be because been before being best both but by came can cannot come continue could describe did do does doing done don down each else \
    even ever every explain few first for from get getting give go going good got great had has have having hello help her here hey hi him his how however i if in into is isn it its just keep know last let like \
    little long look made make making many may me mean more most much must my need new next no not nothing now of off ok okay on once one only or other our out over own per please put rather really right said same say \
    name named names called see she should show simple simply since so some something still such sure suggest recommend summarize translate take tell than thank thanks that the their them then there these they thing things think this those through to together too three four five try two under \
    until up us use used using very want was way we well were what when where which while who whole whose why will with without word words work would write yes yet you your \
    ai ainsi alors apres as assez au aucun aussi autre autres aux avait avant avec avez avoir bien bonjour bon c ca car ce cela celle celui ces cet cette chaque comme comment continue d dans de deja depuis des deux dis dit dois doit \
    donc donne du elle elles en encore entre es est et etait ete etes etre eu expliquer explique faire fais fait faut il ils j je juste l la le les leur leurs lui ma mais me meme merci mes mets mettre moi moins mon montre n ne non nos nom noms \
    notre nous on ont ou oui par parce pas peu peut peux plus plutot pour pourquoi pouvez premier puis qu quand que quel quelle quelles quels qui quoi maintenant appelle rien s sa salut sans se sera ses si sinon son sont sous souvent stp suis sur svp t ta \
    te tes toi ton toujours tous tout toute toutes tres trois quatre cinq trop tu un une utilise va vais vers veut veux voici voir vos votre vous vraiment y \
    aber alle allem allen aller als also am an andere auch auf aus bei beim bin bis bist bitte da damit dann das dass dein deine dem den denn der des die dies diese diesem dieser dieses doch du durch ein eine einem einen einer eines er \
    es euch fur gibt gut hab habe haben hallo hat hatte hier ich ihm ihn ihr ihre im immer in ist ja jede jeder jetzt kann kannst kein keine konnen mach mache machen man mehr mein meine mich mir mit mochte muss nach nicht nichts noch nun \
    nur ob oder ohne schon sehr sein seine sich sie sind so soll sollte sondern uber um und uns unser unter viel vom von vor wann war warum was weil welche welcher welches wenn wer werden wie wieder will wir wird wo wurde zu zum zur danke \
    ahora al algo antes aqui asi con cada como cosa cual cuando cuanto de del desde donde dos el ella ellos en entonces era eres esa ese eso esta estan estas este esto estos fue gracias ha haber hacer haz hasta hay hola la las le lo los \
    mas me mi mis mucho muy nada ni no nos o otra otro para pero poco por porque puede puedes que quien quiero se ser si sin sobre solo son su sus tambien tan tengo tiene todo todos tu tus un una uno usar vamos ver y ya yo \
    agora ainda ao aos ate com como da das dela dele do dos e ela ele eles em essa esse esta estao eu fazer foi isso isto ja mais mas mesmo meu minha muito na nao nas nem nos num o obrigado obrigada ola onde os ou para pela pelo pode porque \
    qual quando quem quero seu sua so sao tambem tem tenho tudo uma vou voce \
    adesso agli alla alle allo anche ancora bene che chi ci ciao come con cosa cosi da dal dalla degli dei del della delle di dove e ecco essere fa fai fare fatto gli grazie ha hai hanno ho i il io la lei loro lui ma mi mio molto ne \
    nel nella noi non o ogni per perche piu poi puoi puo quale quando quello questa questo qui se sei si solo sono sta stato sua sul sulla suo ti tra tu tutti tutto un voglio ";

/// What somebody says who does not know. It has all the words of the question in it, and tells nothing.
const NOT_KNOWN: &[&str] = &[
    "don t know", "do not know", "don t have", "do not have", "doesn t have", "no information", "not specified", "not mentioned", "haven t mentioned", "can t find", "cannot find", "could not find", "couldn t find", "isn t any", "is no mention",
    "ne sais pas", "n ai pas", "ne dispose pas", "ne trouve pas", "aucune information", "pas precise", "pas mentionne", "ne connais pas",
    "weiss nicht", "weiß nicht", "keine information", "nicht erwahnt", "habe keine", "nicht gefunden",
    "no lo se", "no tengo", "no se menciona", "no encuentro", "ninguna informacion", "nao sei", "nao tenho", "nenhuma informacao", "non so", "non ho", "nessuna informazione",
];

/// More would only make a long question fit everything.
const MOST: usize = 24;
/// A long question says what it wants at its beginning or at its end, in letters.
const ENDS: usize = 700;

/// The words of a text, small and without accents, and where they are.
pub fn split(text: &str) -> Vec<(Range<usize>, String)> {
    let mut out = vec![];
    let mut from = None;
    for (at, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_alphanumeric(), from) {
            (true, None) => from = Some(at),
            (false, Some(start)) => {
                out.push((start..at, plain(&text[start..at])));
                from = None;
            }
            _ => {}
        }
    }
    out
}

fn plain(word: &str) -> String {
    word.to_lowercase().chars().map(bare).collect()
}

fn common(word: &str) -> bool {
    COMMON.contains(&format!(" {word} "))
}

fn is_number(word: &str) -> bool {
    word.chars().all(|c| c.is_ascii_digit())
}

/// A word without its ending. Rough, because it only has to find the same word in another form.
fn stem(word: &str) -> &str {
    let fits = |ending: &str, least: usize| {
        let rest = word.strip_suffix(ending)?;
        (rest.chars().count() >= least && rest.contains(['a', 'e', 'i', 'o', 'u', 'y'])).then_some(rest)
    };
    if word.ends_with("ss") || is_number(word) {
        return word;
    }
    let boxes = || ["xes", "ses", "zes", "hes"].iter().any(|e| word.ends_with(e)).then(|| fits("es", 3)).flatten();
    let french = || ["aux", "eux"].iter().any(|e| word.ends_with(e)).then(|| fits("x", 3)).flatten();
    let usual = || [("ings", 3), ("ing", 3), ("ers", 4), ("er", 4), ("ies", 3), ("es", 4), ("ed", 4)].iter().find_map(|(e, least)| fits(e, *least));
    let saved = || word.ends_with("ed").then(|| fits("d", 4)).flatten();
    boxes().or_else(french).or_else(usual).or_else(saved).or_else(|| fits("s", 3)).or_else(|| fits("e", 4)).unwrap_or(word)
}

/// Something a question is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    /// The beginning of a word, so that "colour" finds "colours".
    stem: String,
    /// It is all of the word.
    whole: bool,
    /// The short word behind it that makes it a name, such as "Character A" and "level 3".
    then: Option<String>,
}

impl Term {
    fn new(word: &str) -> Term {
        let stem = stem(word);
        Term { stem: stem.into(), whole: stem == word, then: None }
    }

    /// Short beginnings are in too many other words: "red" is not "reduce".
    fn is(&self, word: &str) -> bool {
        let Some(rest) = word.strip_prefix(&self.stem) else { return false };
        match (self.stem.chars().count(), rest.chars().count()) {
            (_, 0) => true,
            _ if is_number(&self.stem) => false,
            (..=3, _) if self.whole => rest == "s" || rest == "es",
            (..=3, more) => more <= 3,
            (4, more) => more <= 6,
            _ => true,
        }
    }

    fn at(&self, words: &[(Range<usize>, String)], n: usize) -> bool {
        self.is(&words[n].1) && self.then.as_ref().is_none_or(|t| words.get(n + 1).is_some_and(|(_, w)| w == t))
    }
}

/// What a question is about, each thing once.
pub fn terms(question: &str) -> Vec<Term> {
    let text = without_code(question);
    let text = if text.chars().count() > ENDS * 2 {
        let end: String = text.chars().skip(text.chars().count() - ENDS).collect();
        text.chars().take(ENDS).collect::<String>() + " " + &end
    } else {
        text
    };
    let words = split(&text);
    let mut out: Vec<Term> = vec![];
    for (n, (_, word)) in words.iter().enumerate() {
        if common(word) || common(stem(word)) || word.chars().count() < if is_number(word) { 2 } else { 3 } {
            continue;
        }
        let term = Term::new(word);
        // "Character A", but not "character a": there it is only a small word
        let named = words.get(n + 1).filter(|(at, w)| if is_number(w) { w.len() < 4 } else { w.len() == 1 && text[at.clone()].chars().all(char::is_uppercase) });
        let name = named.filter(|_| !is_number(word)).map(|(_, w)| Term { then: Some(w.clone()), ..term.clone() });
        for t in [Some(term), name].into_iter().flatten() {
            if out.iter().all(|o| (&o.stem, &o.then) != (&t.stem, &t.then)) {
                out.push(t);
            }
        }
    }
    out.truncate(MOST);
    out
}

/// Which of these a text speaks of.
pub fn holds(terms: &[Term], text: &str) -> Vec<bool> {
    let words = split(&without_code(text));
    terms.iter().map(|t| (0..words.len()).any(|n| t.at(&words, n))).collect()
}

/// Whether a text speaks of another chat and not of this one, going by their titles. A word that is in both, in any
/// form, tells nothing: "ability" doesn't mean "Knight ability tree" in a chat called "Rogue abilities".
pub fn speaks_of(said: &str, other: &str, this: &str) -> bool {
    let ours = terms(this);
    let words = split(other).into_iter().map(|(_, w)| w).filter(|w| w != "chat" && !holds(&ours, w).contains(&true));
    let apart: Vec<Term> = words.flat_map(|w| terms(&w)).filter(|t| !holds(std::slice::from_ref(t), this)[0]).collect();
    holds(&apart, said).contains(&true)
}

/// These as a search in the index of all messages, where any of them will do.
pub fn query(terms: &[Term]) -> String {
    let mut stems: Vec<String> = terms.iter().map(|t| if is_number(&t.stem) { format!("\"{}\"", t.stem) } else { format!("\"{}\"*", t.stem) }).collect();
    stems.dedup();
    stems.join(" OR ")
}

/// Everything outside of ``` and ```.
fn parts(text: &str) -> Vec<Range<usize>> {
    let (mut out, mut at, mut inside) = (vec![], 0, false);
    for line in text.split_inclusive('\n') {
        let fence = line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~");
        if !fence && !inside {
            out.push(at..at + line.len());
        }
        inside ^= fence;
        at += line.len();
    }
    out
}

fn without_code(text: &str) -> String {
    parts(text).into_iter().map(|r| &text[r]).collect()
}

/// A sentence, or a line that has no end.
struct Sentence {
    at: Range<usize>,
    words: Vec<(Range<usize>, String)>,
    question: bool,
}

fn sentences(text: &str) -> Vec<Sentence> {
    let mut out = vec![];
    let mut add = |from: usize, to: usize| {
        let all = &text[from..to];
        let from = from + all.len() - all.trim_start().len();
        let at = from..from + all.trim().len();
        let words: Vec<_> = split(&text[at.clone()]).into_iter().map(|(r, w)| (r.start + from..r.end + from, w)).collect();
        if !words.is_empty() {
            out.push(Sentence { question: text[at.clone()].trim_end_matches(['*', '_', '"', ')', ' ']).ends_with(['?', '？']), at, words });
        }
    };
    for part in parts(text) {
        let mut from = part.start;
        let mut letters = text[part.clone()].char_indices().peekable();
        while let Some((at, c)) = letters.next() {
            let ends = matches!(c, '。' | '！' | '？') || matches!(c, '.' | '!' | '?' | '…') && letters.peek().is_none_or(|(_, next)| next.is_whitespace() || matches!(next, '"' | ')' | '*' | '_' | '”' | '»'));
            if ends {
                let to = part.start + at + c.len_utf8();
                add(from, to);
                from = to;
            }
        }
        add(from, part.end);
    }
    out
}

/// How much each term says: one that is in few messages says more. `all` is how many messages there are.
pub fn weights<'a>(terms: &[Term], among: impl Iterator<Item = &'a str>, all: usize) -> Vec<f64> {
    let mut in_how_many = vec![0usize; terms.len()];
    for body in among {
        let words: Vec<_> = split(&without_code(body));
        for (n, t) in terms.iter().enumerate() {
            in_how_many[n] += usize::from((0..words.len()).any(|w| t.at(&words, w)));
        }
    }
    in_how_many.into_iter().map(|n| (1.0 + all.max(n) as f64 / n.max(1) as f64).ln()).collect()
}

/// The part of a message that says most about the terms.
#[derive(Debug, PartialEq)]
pub struct Part {
    pub at: Range<usize>,
    /// How much of what was asked it has in it, from 0 to 1.
    pub share: f64,
    /// The same for the name of the conversation, when it is about that.
    pub topic: Option<f64>,
    /// How many of the terms.
    pub terms: usize,
    /// Somebody asked this, and there may be no answer in it.
    pub question: bool,
}

/// How a message is read.
pub struct Reading<'a> {
    pub terms: &'a [Term],
    pub weights: &'a [f64],
    /// What the conversation is called.
    pub title: &'a str,
    pub letters: usize,
}

impl Reading<'_> {
    fn has(&self, words: &[(Range<usize>, String)]) -> Vec<bool> {
        self.terms.iter().map(|t| (0..words.len()).any(|n| t.at(words, n))).collect()
    }

    /// It only asks or says what is asked now, or that it is not known.
    fn tells_nothing(&self, s: &Sentence) -> bool {
        let new = |w: &str| !common(w) && !self.terms.iter().any(|t| t.is(w) || t.then.as_deref() == Some(w));
        let mut words: Vec<&str> = s.words.iter().map(|(_, w)| w.as_str()).collect();
        let text = format!(" {} ", words.join(" "));
        words.retain(|w| new(w));
        words.len() < if s.question { 2 } else { 1 } || NOT_KNOWN.iter().any(|n| text.contains(&format!(" {n} ")))
    }

    fn sum(&self, has: &[bool]) -> f64 {
        has.iter().zip(self.weights).filter(|(h, _)| **h).map(|(_, w)| w).sum()
    }

    /// How much of the question the name of the conversation has in it, when that is what the name is about: all said
    /// in "Pricing" may matter for "Write the text about our pricing", whether it has that word in it or not.
    fn topic(&self) -> Option<f64> {
        let words = split(self.title);
        let telling = terms(self.title).iter().filter(|t| t.then.is_none()).count();
        let has = self.has(&words);
        let named = words.iter().filter(|(_, w)| self.terms.iter().any(|t| t.is(w))).count();
        (named > 0 && named * 2 >= telling).then(|| self.sum(&has) / self.sum(&vec![true; has.len()]).max(f64::MIN_POSITIVE))
    }

    pub fn best(&self, text: &str) -> Option<Part> {
        let all = sentences(text);
        let useful: Vec<bool> = all.iter().map(|s| !self.tells_nothing(s)).collect();
        let has: Vec<Vec<bool>> = all.iter().map(|s| self.has(&s.words)).collect();
        let total = self.sum(&vec![true; self.terms.len()]).max(f64::MIN_POSITIVE);
        let topic = self.topic();
        let letters = |from: usize, to: usize| text[all[from].at.start..all[to].at.end].chars().count();
        // the shortest run of sentences with the most of what was asked
        let mut best: Option<(f64, usize, usize, usize)> = None;
        for from in (0..all.len()).filter(|n| useful[*n]) {
            let mut have = vec![false; self.terms.len()];
            for to in (from..all.len()).take_while(|to| useful[*to] && (*to == from || letters(from, *to) <= self.letters)) {
                have.iter_mut().zip(&has[to]).for_each(|(h, new)| *h |= new);
                let count = have.iter().filter(|h| **h).count();
                if count == 0 && topic.is_none() {
                    continue;
                }
                let share = self.sum(&have) / total;
                if best.is_none_or(|(b, ..)| share > b + 1e-9) {
                    best = Some((share, count, from, to));
                }
            }
        }
        let (share, terms, first, last) = best?;
        // a little of what is around it makes it easier to understand
        let (mut from, mut to) = (first, last);
        let short = self.letters * 2 / 3;
        while to + 1 < all.len() && useful[to + 1] && letters(from, to + 1) <= short {
            to += 1;
        }
        while from > 0 && useful[from - 1] && letters(from - 1, to) <= short {
            from -= 1;
        }
        let at = if letters(from, to) <= self.letters { all[from].at.start..all[to].at.end } else { self.around(text, &all[first]) };
        Some(Part { at, share, topic, terms, question: (first..=last).all(|n| all[n].question) })
    }

    /// The part of a long sentence that begins a little before the first word that was asked for.
    fn around(&self, text: &str, s: &Sentence) -> Range<usize> {
        let first = (0..s.words.len()).find(|n| self.terms.iter().any(|t| t.at(&s.words, *n))).unwrap_or(0);
        let mut from = first;
        while from > 0 && text[s.words[from - 1].0.start..s.words[first].0.start].chars().count() <= self.letters / 4 {
            from -= 1;
        }
        let mut to = first;
        while to + 1 < s.words.len() && text[s.words[from].0.start..s.words[to + 1].0.end].chars().count() <= self.letters {
            to += 1;
        }
        let begin = if from == 0 { s.at.start } else { s.words[from].0.start };
        let end = if to + 1 == s.words.len() { s.at.end } else { s.words[to].0.end };
        begin..end
    }
}

/// The words of a text that tell what it is about, to know two that say the same.
pub fn gist(text: &str) -> Vec<String> {
    let mut out: Vec<String> = split(text).into_iter().map(|(_, w)| w).filter(|w| !common(w)).collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_chat_is_meant_only_by_a_word_of_its_own() {
        let knight = |said: &str| speaks_of(said, "Knight ability tree", "Rogue abilities");
        assert!(knight("Show me the diagram of the knight") && knight("the Knights' one"));
        assert!(!knight("Fix the diagram") && !knight("Make this ability cost 400 XP") && !knight("Which abilities are in it?"));
        // what is in a code block was not said about it
        assert!(!knight("Repair it\n```\nknight --> rogue\n```"));
        assert!(speaks_of("the one of the main chat", "Main chat", "Rogue abilities") && !speaks_of("the one in this chat", "Main chat", "Rogue abilities"));
        assert!(!speaks_of("Change the ability tree", "Ability tree", "Ability tree"));
    }
}
