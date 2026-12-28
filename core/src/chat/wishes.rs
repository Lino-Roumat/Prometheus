//! What a person's own words ask for: a look that changes nothing, a change, or neither. `review.rs` keeps a chat
//! read-only with this. Words are never certain, so the screen also shows the mode and has a button that ends it.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wish {
    /// To look and report. The chat is read-only from here on.
    Review,
    /// To change something, which ends that.
    Change,
    /// A question or a remark. The chat stays as it is.
    Neither,
}

/// `project` is true in a chat of a project, where a review means that project unless something else is named.
pub fn wish(words: &str, project: bool) -> Wish {
    let words = own_words(words);
    if forbids(&words) {
        Wish::Review
    } else if changes(&words) {
        // "check the login for mistakes and repair them" asks for both, and the change is part of it
        Wish::Change
    } else if reviews(&words) && (project || SUBJECT.is_match(&words)) {
        Wish::Review
    } else {
        Wish::Neither
    }
}

/// A skill whose name says that it looks things over.
pub fn named(skill: &str) -> bool {
    reviews(skill)
}

/// The person agrees and says nothing else. What to is in the question before it.
pub fn agrees(words: &str) -> bool {
    static YES: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)^(?:yes|yep|yeah|sure|ok(?:ay)?|of course|please do|sounds good|go ahead|oui|d['’]accord|bien sûr|volontiers|vas-y|allez-y)(?:[ ,]+(?:please|thanks|thank you|merci|stp|svp|s['’]il (?:te|vous) plaît))?[.! ]*$"
    ).unwrap());
    YES.is_match(words.trim())
}

/// The end of an answer offers to change something, so that a bare "yes" means that change.
pub fn offers(answer: &str) -> bool {
    static OFFER: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(
        r"(?i)\b(?:want me to|like me to|shall i|should i|may i|can i|veux-tu que je|voulez-vous que je|souhaitez-vous que je|dois-je|puis-je)\s+(?:(?:also|now|then|just|please|try to|help(?: you)?(?: to)?|go (?:on|ahead) and|le|la|les)\s+){{0,2}}(?:{STRONG}|{WEAK})\b[^?]*\?[^?]*$"
    )).unwrap());
    let end = answer.char_indices().rev().nth(400).map_or(0, |(at, _)| at);
    OFFER.is_match(&answer[end..])
}

// A bare verb such as "fix" is a request, whatever comes behind it.
const STRONG: &str = r"fix|implement|apply|edit|modify|change|update|patch|rename|delete|remove|refactor|commit|push|merge|replace|rewrite|rework|redo|redesign|restyle|restore|revert|undo|move|swap|insert|improve|optimi[sz]e|clean|convert|migrate|upgrade|downgrade|bump|increase|decrease|reduce|resize|align|center|centre|hide|enable|disable|turn|set|save|repair|correct|resolve|solve|address|integrate|publish|deploy|corrige[rz]?|modifie[rz]?|applique[rz]?|répare[rz]?|implémente[rz]?|change[rz]|supprime[rz]?|efface[rz]?|enlève|enlever|enlevez|retire[rz]?|remplace[rz]?|renomme[rz]?|déplace[rz]?|refais|refaire|refaites|améliore[rz]?|nettoie|nettoyer|nettoyez|mets|mettre|mettez|enregistre[rz]?|annule[rz]?";
// These can also ask for words, as in "write a summary".
const WEAK: &str = r"add|create|write|make|build|generate|design|draft|prepare|put|ajoute[rz]?|crée[rz]?|créer|cree[rz]?|écris|écrire|écrivez|fais|faire|faites|construis|construire|construisez|génère|générer|générez|prépare[rz]?";
/// What a report or an answer is called.
const REPLY: &str = r"summar(?:y|ies)|reviews?|reports?|audits?|explanations?|overviews?|comparisons?|analys[ei]s|recaps?|notes?|answers?|repl(?:y|ies)|responses?|suggestions?|recommendations?|examples?|proposals?|assessments?|estimates?|rankings?|conclusions?|decisions?|guess(?:es)?|lists?|tables?|plans?|résumés?|rapports?|listes?|tableaux?|explications?|comparaisons?|bilans?|synthèses?|details?|détails?";

static SUBJECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
    // a book review in a chat without a project needs neither file tools nor a warning about what was not read
    r"(?i)\b(github|repos?|repositories|repository|pull[ -]request|pr[s]?|project|projet|dépôt|code|codebase|diff|files?|fichiers?|folder|dossier|bugs?|read[ -]only|lecture seule)\b"
).unwrap());

/// Without what the person quotes, pastes as code or writes out for a tool.
fn own_words(words: &str) -> String {
    static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)```.*?(?:```|$)|`[^`\n]*`|"[^"\n]*"|“[^”\n]*”|«[^»\n]*»"#).unwrap());
    static CITED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s*>.*$").unwrap());
    // a tool by its name, with what it gets, and everything behind that
    static CALLS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?mi)\buse: \w+ ¤.*$").unwrap());
    let (mut out, mut depth) = (String::new(), 0);
    // before the quotes, because JSON is full of them
    for c in words.chars() {
        match c {
            '{' => depth += 1,
            '}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    out.push('¤');
                }
            }
            c if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let out = CALLS.replace_all(&out, "");
    let out = QUOTED.replace_all(&out, "¤");
    CITED.replace_all(&out, "").into_owned()
}

/// "Don't change anything", and not "don't change the footer".
fn forbids(words: &str) -> bool {
    static ALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?ix)(?:
            (?:\b(?:do\s+not|don['’]?t|never|without)\s+(?:edit|chang|modify|modifi|writ|touch)(?:e|ing|y)?(?:\s+or\s+\w+)?
              (?:\s+(?:to\s+)?(?:anything|any\s+(?:files?|code|thing)|(?:the\s+|my\s+|this\s+)?(?:code|files?|project|repo(?:sitory)?)|it|them|this))?(?:\s+(?:yet|for\s+now|now))?)
            |(?:(?:^|[,.;:(]\s*|\b(?:with|make|please|but|and)\s+)no\s+(?:edits|changes)(?:\s+(?:yet|for\s+now|please))?)
            |(?:\b(?:fix|change|edit|modify|touch)\s+nothing(?:\s+(?:yet|for\s+now))?)
            |(?:\bne\s+(?:change|modifie|touche|corrige)[rz]?\s+(?:à\s+)?rien)
            |(?:\bsans\s+(?:rien\s+)?(?:changer|modifier|toucher)(?:\s+(?:à\s+)?quoi\s+que\s+ce\s+soit)?)
        )\s*(?:$|[-.,;:!?)–—\n]|(?:and|but|just|only|et|mais)\b)"
    ).unwrap());
    ALL.is_match(words)
}

/// It asks to look something over. Reviews that people wrote about a product are none of that.
fn reviews(words: &str) -> bool {
    static LOOK: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(review|code reviews|audits?|auditer|audite[rz]?|auditing|reviewing|inspect|inspecte[rz]?|examine[rz]?|analy[sz]e (this |the |my )?(code|files?|folder|changes)|revise le code|revue|relis|relire|look over|look for (bugs|mistakes)|check .{0,80} for (bugs|errors|mistakes)|(in|as|en|stay|keep it|remain|strictly) (read[ -]only|lecture seule)|(read[ -]only|lecture seule) (mode|review|audit|please))\b|^\W*(read[ -]only|lecture seule)\b"
    ).unwrap());
    // "do the review" begins one, and "what did the review find" speaks of one
    static BEGINS: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:do|run|start|begin|continue|finish|complete|redo|repeat|perform|resume)\s+(?:[\w-]+\s+){0,4}(?:review|audit)\b"
    ).unwrap());
    static SPOKEN_OF: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?ix)\b(?:the|your|that|our|my|last|previous|earlier|a|an|based\s+on|from|after)\s+(?:[\w-]+\s+)?review\s+(?:section|page|card|form|widget|component|slider|carousel|stars?|system|button|tab|score|rating|feature)s?\b
            |\b(?:from|after|based\s+on)\s+(?:(?:the|your|our|this|that)\s+)?(?:(?:last|previous|first)\s+)?(?:review|audit)\b
            |\bfor\s+(?:a\s+)?(?:code\s+)?review\b
            |\b(?:the|your|that|our|last|previous|earlier)\s+(?:(?:last|previous|first|code|security)\s+)?(?:review|audit)\b
            |\b(?:customer|user|client|product|book|film|movie|restaurant|hotel|store|google|amazon|online|published|star|positive|negative|fake)\s+review\b"
    ).unwrap());
    if BEGINS.is_match(words) {
        return true;
    }
    let words = SPOKEN_OF.replace_all(words, " ");
    crate::github::intent::audit(&words) || LOOK.is_match(&words)
}

/// One of its sentences tells the model to change something. A question about a change is none.
fn changes(words: &str) -> bool {
    static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[.!?]+(?:\s+|$)|[;\n]+").unwrap());
    let lines: Vec<&str> = words.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    // of a long text that was pasted, only the edges are the person's own
    let lines = if lines.len() > 12 { vec![lines[0], lines[lines.len() - 1]] } else { lines };
    lines.iter().any(|line| {
        let mut from = 0;
        let mut any = false;
        for end in END.find_iter(line) {
            any |= sentence(&line[from..end.start()], end.as_str().contains('?'));
            from = end.end();
        }
        any || sentence(&line[from..], false)
    })
}

fn sentence(words: &str, question: bool) -> bool {
    static SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\s*[,–—]\s*|\s+-\s+|\s+(?:and|then|but|so|et|puis|mais|alors)\s+").unwrap());
    // what comes behind these belongs to what is asked: "tell me how to find and fix it"
    static ASKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)^(?:please\s+|can you\s+|could you\s+)?(?:how|what|why|which|who|where|when|whether|do|does|did|is|are|was|were|would|should|explain|tell|show|describe|list|say|compare|summari[sz]e|give|comment|pourquoi|quel(?:le)?s?|qu|que|est-ce|explique[rz]?|dis|dites|montre[rz]?|décris|décrivez|résume[rz]?)\b"
    ).unwrap());
    static OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:how|what|why|which|whether|would|should|comment|pourquoi|quel(?:le)?s?)\b").unwrap());
    // "Fix it, please?" is a request with a question mark
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)[\s,]+(?:please|ok(?:ay)?|right|stp|svp|s['’]il (?:te|vous) plaît|d['’]accord)\s*$").unwrap());
    let words = words.trim_start_matches(|c: char| c.is_whitespace() || c.is_ascii_digit() || "-*•.)(:".contains(c));
    let asks = ASKS.is_match(words);
    let tagged = TAG.is_match(words);
    let mut open = false;
    SPLIT.split(words).any(|part| {
        let told = !open && request(part, question && !tagged);
        open |= asks && OPEN.is_match(part);
        told
    })
}

/// `question` when it ends with a question mark. Then only "can you ..." asks for something to be done.
fn request(part: &str, question: bool) -> bool {
    static LEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?ix)^(?:please|pls|now|also|just|first|next|finally|instead|ok(?:ay)?|yes|yep|yeah|sure|great|good|nice|perfect|thanks|thank\s+you|alright|all\s+right|right|cool|actually|maybe|then|and|so
            |let['’]?s|let\s+us|go\s+ahead\s+and|go\s+on\s+and|i\s+(?:want|need)\s+you\s+to|i(?:['’]d|\s+would)\s+like\s+you\s+to|(?:i|we)\s+(?:want|need|have)\s+to|(?:i|we)(?:['’]d|\s+would)\s+like\s+to|we\s+should|you\s+(?:can|may|should|could)|feel\s+free\s+to
            |maintenant|ensuite|aussi|oui|d['’]accord|merci|super|parfait|allons-y|vas-y|je\s+veux\s+que\s+tu|il\s+faut|on\s+peut|s['’]il\s+(?:te|vous)\s+plaît|stp|svp)(?:[\s:]+|$)"
    ).unwrap());
    static CAN_YOU: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)^(?:(?:can|could|would|will) you|(?:can|could|shall) we|(?:peux|pourrais)-tu|(?:pouvez|pourriez)-vous|tu peux|vous pouvez|est-ce que tu peux)\s+"
    ).unwrap());
    let mut rest = part.trim();
    let mut asked = !question;
    loop {
        if asked && told(rest) {
            return true;
        }
        if let Some(m) = CAN_YOU.find(rest) {
            asked = true;
            rest = &rest[m.end()..];
        } else if let Some(m) = LEAD.find(rest) {
            rest = &rest[m.end()..];
        } else {
            return false;
        }
    }
}

/// It begins with telling the model to do something.
fn told(words: &str) -> bool {
    static GO: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?ix)^(?:
            do\s+(?:it|that|this|so|them|both|all(?:\s+of\s+(?:it|them|that))?|(?:the\s+)?(?:first|second|third|last|next|other|others|rest|fix(?:es)?|changes?|work)(?:\s+(?:one|two|three|ones))?|\#?\d+)(?:\s+(?:please|now|for\s+me|then))?\s*$
            |go\s+(?:ahead|for\s+it)\s*$|proceed\s*$|make\s+it\s+so\s*$|ship\s+it\b
            |(?:go\s+ahead|proceed|continue|start)\s+with\s+(?:(?:the|these|those|this|that|your|all|proposed)\s+)*(?:fix(?:es)?|changes?|edits?|patch|implementation|work|plan)\b
            |start\s+(?:editing|fixing|coding|working|implementing|building|changing)\b
            |(?:exit|leave|end|stop)\s+(?:the\s+)?(?:review|read[\s-]only)(?:\s+mode)?\s*$
            |passe[rz]?\s+en\s+mode\s+édition\b
            |(?:fais|faites)[\s-](?:le|la|les|ça)\b
            |(?:open|send|close|reopen)\s+(?:(?:a|the|this|that)\s+)(?:new\s+)?(?:pr|pull\s+request|issue)\b
            |(?:re)?(?:run|start|launch|install)\s+(?:[\w-]+\s+){0,3}(?:it|tests?|app|server|build|program|script|game|commands?|dependencies|packages?|¤)(?:$|\W)
            |(?:lance[rz]?|exécute[rz]?|démarre[rz]?|installe[rz]?)\s+(?:[\w-]+\s+){0,3}(?:tests?|app|appli|serveur|programme|script|jeu|commandes?|dépendances|¤)(?:$|\W)
            |(?:i|we)(?:\s+(?:want|need)|['’]d\s+like|\s+would\s+like)\s+(?:an?|another|the)\s+\S+
            |(?:je\s+(?:veux|voudrais)|j['’]aimerais)\s+(?:une?|la|le|des)\s+\S+
        )"
    ).unwrap());
    static VERB: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)^(?:(?P<strong>{STRONG})|{WEAK})(?:\s+(?P<what>.*))?$")).unwrap());
    // "commit history", "update me", "make sure": the first word is no request there
    static NO_REQUEST: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?ix)^(?:(?:commit|change)\s+(?:history|log|logs|messages?|requests?)|merge\s+conflicts?|patch\s+notes?|update\s+(?:me|us)|build\s+(?:status|logs?|output|errors?|failures?|times?|on)|push\s+back|address\s+bar|set\s+aside|move\s+on|clean\s+code
            |make\s+(?:sure|sense|clear)|(?:write|put)\s+(?:it|this|that)\s+(?:in|into)\s+(?:french|english|simple|plain|other|your)|\S+\s+(?:nothing|none|rien))\b"
    ).unwrap());
    static OWN: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)^(?:your|ta|ton|votre)\s+(?:[\w-]+\s+)?(?:{REPLY}|mind|tone|words|wording|language)\b|^(?:the|this|that)\s+(?:review|audit|summary|explanation)\s*(?:$|[:(]|(?:with|to|in|as|for)\b)")).unwrap());
    static WORDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(
        r"(?i)^(?:(?:me|us|nous|moi|a|an|the|this|your|my|one|some|any|short|brief|quick|long|longer|full|complete|final|detailed|simple|new|more|clear|of|all|better|un|une|le|la|les|des|petit|court|-moi)\s+)*(?:{REPLY})\b(?P<of>.*)$"
    )).unwrap());
    // "a notes app" and "notes.md" are things to make, although they begin like an answer
    static THING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:\.\w{1,5}\b|\s+(?:apps?|pages?|files?|components?|views?|screens?|sections?|buttons?|features?|tabs?|widgets?|cards?|forms?)\b)").unwrap());
    if GO.is_match(words) {
        // "I want a summary"
        let what = words.split_once(|c: char| c.is_whitespace()).map_or("", |(_, rest)| rest);
        let what = what.trim_start_matches(|c: char| c.is_alphabetic()).trim_start();
        return !WORDS.is_match(what);
    }
    let Some(found) = VERB.captures(words).filter(|_| !NO_REQUEST.is_match(words)) else { return false };
    let what = found.name("what").map_or("", |m| m.as_str());
    let follows = ["save", "fix", "implement", "apply"].iter().any(|v| words.to_lowercase().starts_with(v));
    if OWN.is_match(what) && !follows {
        return false;
    }
    if found.name("strong").is_some() {
        return true;
    }
    match WORDS.captures(what) {
        Some(w) => THING.is_match(&w["of"]),
        None => !what.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(wanted: Wish, project: bool, words: &[&str]) {
        let wrong: Vec<_> = words.iter().map(|w| (w, wish(w, project))).filter(|(_, got)| *got != wanted).collect();
        assert!(wrong.is_empty(), "not {wanted:?}: {wrong:#?}");
    }

    #[test]
    fn a_review_begins_when_it_is_asked_for() {
        all(Wish::Review, true, &["Review PR #3", "Review the PR and tell me what to fix", "/requesting-code-review file.py", "Look over shop.py", "Audit", "Audit these files.", "Analyse ce projet", "En lecture seule", "In read-only mode, look at the login", "Check the login for mistakes",
            "Don't edit anything", "Do not change any files yet", "Look at the header, no changes please", "Fix nothing yet, just explain", "Ne change rien", "Do the review again", "Continue the audit", "Review the change I made", "Write a review of this project",
            "Review page.tsx", "Review my plan to delete the old files", "Audit the code and update me on what you found", "Run a security audit", "Fix the header? Don't change anything, only tell me"]);
        all(Wish::Review, false, &["Audit this repository", "Review PR #3", "Analyse ce projet", "Do not edit anything", "Review this code"]);
        assert_ne!(wish("Write a book review", false), Wish::Review);
        all(Wish::Neither, false, &["Review the best grinders", "Look up reviews of headphones", "Relis mon article", "Look up reviews of code editors"]);
    }

    #[test]
    fn everyday_words_begin_no_review() {
        all(Wish::Neither, true, &["Look up reviews of coffee grinders", "What do the customer reviews say?", "What did the review find?", "Your last review was good", "Why are there no changes in the footer?", "Preview this page", "Use: open_pull_request {\"title\":\"Review\"}"]);
        all(Wish::Change, true, &["Add a page with customer reviews", "Add a review section to the page", "Fix the header but don't change the footer", "Fix the header without changing the footer", "Fix it, don't change anything else", "Make the field read-only"]);
    }

    #[test]
    fn asking_for_a_change_ends_it() {
        all(Wish::Change, true, &["Make the button blue", "Create a landing page", "Let's fix the first one", "Let’s fix the first one", "Yes, do it", "Ajoute un bouton", "Fix it", "Now make the change.", "Open a new PR", "Exit review mode", "Go ahead with the fixes", "Go ahead",
            "Please apply the patch", "Fix the issues from your review", "Corrige le problème", "Build 1.28.4 to patch the bugs.", "Can you make the header smaller?", "Could you please remove the footer?", "I want you to rename the file", "I'd like a dark mode",
            "The header is too big, make it smaller", "Thanks! Now turn the title red", "Looks good. Please merge it", "Change \"Home\" to \"Start\"", "Do the first one", "Do these:\n- make the button blue\n- remove the footer", "Check the login for mistakes and fix them",
            "Explain the bug and fix it", "Run the tests", "Start the app", "Undo that", "Peux-tu changer la couleur ?", "Fais une page de contact", "Mets le titre en rouge", "Vas-y, corrige tout", "Create a notes app", "Write notes.md", "Fix it, please?", "If you agree, delete the old file",
            "Apply the review comments", "Go ahead and implement 1 and 3", "Save your review as review.md", "Write a test for the login", "Replace the logo", "Add dark mode", "Update the readme", "I want to add a page", "Alright, implement your suggestions", "Tu peux corriger ça ?"]);
    }

    #[test]
    fn questions_and_remarks_leave_it_as_it_is() {
        all(Wish::Neither, true, &["What fixes would you apply?", "Continue in French", "Please explain how to fix it", "Write a summary", "Open file src/main.ts", "Open PR #42", "Send the code for review", "Update me on what you found", "Commit history: what do you see?", "What else did you find?",
            "Continue with the rest of the files", "Tell me how to find and fix it", "Make a list of the worst ones", "Write me a short report", "Make sure you looked at everything", "How would you fix the first one, change the header or remove it?", "What happens if I delete it?", "Should I change the colour?",
            "Can you explain that?", "Do the same for the other files", "Thanks!", "I want to know more", "Show me the change", "Why did you change it?", "Fais un résumé", "Explique la première", "Rewrite your answer in simple words", "Add more details", "Merge conflicts: which files?",
            "Continue in French. Use: write_file {\"path\":\"new.js\",\"text\":\"fix it\"}", "What does this mean?\n```\nremove the footer\n```", "What is \"fix the header\" about?", "Yes", "I want a summary", "Is the fix hard?"]);
    }

    #[test]
    fn a_yes_belongs_to_what_was_offered() {
        for yes in ["Yes", "yes please", "OK!", "Oui, merci", "Go ahead."] {
            assert!(agrees(yes), "{yes}");
        }
        for no in ["Yes, but only the first", "No", "Okay, what else?"] {
            assert!(!agrees(no), "{no}");
        }
        for offer in ["I found two bugs. Would you like me to fix them?", "Shall I go on and add the missing test?", "Veux-tu que je corrige le titre ?"] {
            assert!(offers(offer), "{offer}");
        }
        for other in ["Would you like me to look at the other files?", "I would fix the login first.", "Shall I explain how to fix it?", ""] {
            assert!(!offers(other), "{other}");
        }
    }
}
