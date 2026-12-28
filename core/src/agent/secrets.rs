//! Keeps passwords of the project out of what a program writes, because that goes to the model and stays in
//! the chat. Programs may use them: an app often needs its own keys to run.

use super::place::is_secret;
use ignore::WalkBuilder;
use regex::Regex;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use url::Url;

/// Shorter values, such as "true" and "3000", are not passwords, and hiding them would spoil the text.
const SHORTEST: usize = 8;
/// Unless their name says that they are one, and they don't look like a word or a number.
const SHORTEST_NAMED: usize = 6;
/// The parts of a key and of a secret address. Shorter ones say little.
const PART: usize = 16;

#[derive(Default)]
pub struct Secrets(Mutex<Vec<String>>);

impl Secrets {
    /// Looks at the project's password files, near the top where they usually are.
    pub fn learn(&self, project: &Path) {
        let skip = ["node_modules", "target", ".git", ".venv", "venv"];
        let files = WalkBuilder::new(project).standard_filters(false).max_depth(Some(4)).filter_entry(move |e| !skip.contains(&e.file_name().to_string_lossy().as_ref())).build();
        let mut found = Found::default();
        for f in files.flatten().filter(|f| f.file_type().is_some_and(|t| t.is_file()) && is_secret(&f.file_name().to_string_lossy())) {
            if f.metadata().is_ok_and(|m| m.len() < 200_000) {
                found.file(&words(&fs::read(f.path()).unwrap_or_default()));
            }
        }
        let mut found: Vec<String> = found.0.into_iter().collect();
        // the longest first, in case one holds another
        found.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        *self.0.lock().unwrap() = found;
    }

    pub fn hide(&self, text: &str) -> String {
        self.0.lock().unwrap().iter().fold(text.to_string(), |t, v| if t.contains(v) { t.replace(v, "[hidden]") } else { t })
    }
}

/// Windows PowerShell writes files with two bytes for each letter. A key store holds no words at all.
fn words(data: &[u8]) -> String {
    let pairs = |from: fn([u8; 2]) -> u16| String::from_utf16_lossy(&data[2..].as_chunks::<2>().0.iter().map(|b| from(*b)).collect::<Vec<_>>());
    let text = match data {
        [0xFF, 0xFE, ..] => pairs(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => pairs(u16::from_be_bytes),
        _ => String::from_utf8_lossy(data).trim_start_matches('\u{feff}').into(),
    };
    if text.contains('\0') { String::new() } else { text }
}

/// Whether the name of a value says that nobody else may know it.
fn is_private(name: &str) -> bool {
    static PRIVATE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)pass|pwd|secret|token|credential|phrase|mnemonic|webhook|private|signature|(?:^|[^a-z])(?:api|access|account|auth|encryption|master|service|shared|signing|ssh)?[_. -]?(?:key|auth|pin|seed|sas|sig|dsn)(?:$|[^a-z])|Key$").unwrap()
    });
    PRIVATE.is_match(name)
}

/// Long and mixed up, as only a machine writes.
fn is_random(part: &str) -> bool {
    let has = |what: fn(&char) -> bool| part.chars().filter(what).count();
    let digits = has(char::is_ascii_digit);
    part.len() >= PART && digits >= 2 && (has(char::is_ascii_uppercase) >= 2 || (digits >= 4 && !part.contains('-')))
}

#[derive(Default)]
struct Found(HashSet<String>);

impl Found {
    fn file(&mut self, text: &str) {
        if let Ok(all @ (Value::Object(_) | Value::Array(_))) = serde_json::from_str(text) {
            return self.json("", &all);
        }
        self.keys(text);
        self.lines(text);
    }

    fn json(&mut self, name: &str, value: &Value) {
        match value {
            Value::Object(all) => all.iter().for_each(|(name, v)| self.json(name, v)),
            Value::Array(all) => all.iter().for_each(|v| self.json(name, v)),
            Value::String(v) => self.value(name, v),
            Value::Number(n) if is_private(name) => self.value(name, &n.to_string()),
            _ => {}
        }
    }

    /// The lines of a key, which programs also write one by one, or as one line with "\n" in it.
    fn keys(&mut self, text: &str) {
        static KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)-----BEGIN [^-]+-----(.*?)(?:-----END|$)").unwrap());
        for key in KEY.captures_iter(text) {
            let lines = key[1].split(['\n', '\r']).flat_map(|l| l.split("\\n")).flat_map(|l| l.split("\\r")).map(|l| l.trim_matches(|c: char| c.is_whitespace() || "\"'\\,+".contains(c)));
            // "Proc-Type: 4,ENCRYPTED" and the like are no part of the key itself
            self.0.extend(lines.filter(|l| l.len() >= SHORTEST && !l.contains([' ', ':'])).map(String::from));
        }
    }

    /// Settings such as NAME=value and "name": "value", in any of the common ways to write them.
    fn lines(&mut self, text: &str) {
        // also several in one line, and a value in quotes that goes on in the next one
        static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)([\w.$-]+)["']?\s*(?:=>|[:=])\s*(?:"((?:[^"\\]|\\.)*)"|'([^']*)'|`([^`]*)`)"#).unwrap());
        static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<([\w.:-]+)[^<>]*>([^<>]+)</"#).unwrap());
        static PAIR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)(?:key|name)\s*=\s*"([^"]+)"[^<>]*?value\s*=\s*"([^"]+)""#).unwrap());
        // .netrc
        static LOGIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)(?:^|\s)(password|account)\s+(\S+)").unwrap());
        for c in QUOTED.captures_iter(text) {
            if let Some(v) = c.get(2) {
                self.value(&c[1], v.as_str());
                self.value(&c[1], &unescaped(v.as_str()));
            }
            if let Some(v) = c.get(3).or(c.get(4)) {
                self.value(&c[1], v.as_str());
            }
        }
        for c in TAG.captures_iter(text).chain(PAIR.captures_iter(text)).chain(LOGIN.captures_iter(text)) {
            self.value(&c[1], &c[2]);
        }
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(['#', ';', '<']) && !l.starts_with("-----")) {
            self.line(line);
        }
    }

    fn line(&mut self, line: &str) {
        // an address such as https://... is not a name and its value, but //registry.npmjs.org/:_authToken=... is one
        let named = line.split_once('=').filter(|(name, _)| !name.contains("://")).or_else(|| line.split_once(':').filter(|(_, v)| !v.starts_with("//")));
        let Some((name, value)) = named.filter(|(name, _)| name.len() < 120) else {
            // a line of a key file, or an address with a password in it
            if !line.contains(' ') {
                self.value("", line);
            }
            return;
        };
        let value = value.trim();
        if value.starts_with(['"', '\'', '`', '{', '[']) {
            // in quotes, which was looked at above, or several values
            if let Ok(all @ (Value::Object(_) | Value::Array(_))) = serde_json::from_str(value.trim_end_matches(',')) {
                self.json(name, &all);
            }
            // quotes that never end are a part of the value
            if value.starts_with(['{', '[']) || value[1..].contains(&value[..1]) {
                return;
            }
        }
        static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+(?:#|;|//).*$").unwrap());
        let bare = COMMENT.replace(value, "");
        for v in [value, &bare] {
            self.value(name, v.trim_end_matches([',', ';']).trim_matches(['"', '\'']));
        }
    }

    fn value(&mut self, name: &str, value: &str) {
        let value = value.trim();
        if value.contains("-----BEGIN ") {
            return self.keys(value);
        }
        if value.starts_with('{') && name != "{" {
            // a whole file of an account in one value
            if let Ok(all @ Value::Object(_)) = serde_json::from_str(value) {
                return self.json("{", &all);
            }
        }
        if let Some(address) = value.contains("://").then(|| Url::parse(value).ok()).flatten() {
            return self.address(name, value, &address);
        }
        let private = is_private(name);
        let mixed = value.chars().any(char::is_alphabetic) && value.chars().any(|c| !c.is_alphabetic());
        let long = value.len() >= SHORTEST || (private && mixed && value.len() >= SHORTEST_NAMED);
        // a sentence is only a password when its name says so
        if long && (private || !value.contains(char::is_whitespace)) {
            self.0.insert(value.into());
            self.0.extend(value.contains('\n').then(|| value.lines().map(str::trim).filter(|l| l.len() >= PART).map(String::from)).into_iter().flatten());
        }
    }

    /// Public addresses are often in the same file. Some are as good as a password, such as a webhook, or hold one.
    fn address(&mut self, name: &str, value: &str, address: &Url) {
        let mut parts: Vec<String> = address.path_segments().into_iter().flatten().filter(|p| is_random(p)).map(String::from).collect();
        parts.extend(address.query_pairs().filter(|(k, v)| v.len() >= SHORTEST && (is_private(k) || is_random(v))).map(|(_, v)| v.into_owned()));
        if let Some(password) = address.password().or((!address.username().is_empty()).then_some(address.username())) {
            // as it is written there, and as it is
            let plain = url::form_urlencoded::parse(format!("p={}", password.replace('+', "%2B")).as_bytes()).next().map(|(_, v)| v.into_owned());
            parts.extend([Some(password.to_string()), plain].into_iter().flatten().filter(|p| p.len() >= SHORTEST_NAMED));
        }
        let web = matches!(address.scheme(), "http" | "https");
        if !parts.is_empty() || !web || (is_private(name) && address.path().len() > 1) {
            self.0.insert(value.into());
        }
        self.0.extend(parts);
    }
}

/// What a value in double quotes stands for.
fn unescaped(value: &str) -> String {
    serde_json::from_str(&format!("\"{}\"", value.replace('\n', "\\n").replace('\r', ""))).unwrap_or_else(|_| value.replace("\\\"", "\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn learned(name: &str, file: impl AsRef<[u8]>) -> Secrets {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join(name), file).unwrap();
        fs::write(t.path().join("a.txt"), "OTHER=not-a-secret-file\n").unwrap();
        let s = Secrets::default();
        s.learn(t.path());
        s
    }

    #[test]
    fn passwords_are_hidden_and_the_rest_stays() {
        let s = learned(".env", "# keys\nAPI_KEY=\"sk-123456789\"\nPORT=3000\nSITE=https://example.com/home\nDB=postgres://me:pass@host/db\nTITLE=\"My little shop\"\nDEBUG=true\nPASS_LENGTH=12\n");
        assert_eq!(s.hide("key sk-123456789 on 3000 at https://example.com/home not-a-secret-file"), "key [hidden] on 3000 at https://example.com/home not-a-secret-file");
        assert_eq!(s.hide("postgres://me:pass@host/db"), "[hidden]");
        assert_eq!(s.hide("My little shop, debug true, 12 files"), "My little shop, debug true, 12 files");
    }

    #[test]
    fn every_common_way_to_write_a_password_is_known() {
        for (name, file, secret) in [
            (".env", "TOKEN=abcdefgh12345 # for the tests\n", "abcdefgh12345"),
            (".env", "TOKEN='abcdefgh12345' # for the tests\n", "abcdefgh12345"),
            (".env", "export TOKEN=abcdefgh12345\r\n", "abcdefgh12345"),
            (".env", "DB_PASSWORD=\"correct horse battery staple\"\n", "correct horse battery staple"),
            (".env", "DB_PASSWORD=correct horse battery staple\n", "correct horse battery staple"),
            (".env", "DB_PASSWORD=with#sign12\n", "with#sign12"),
            (".env", "DB_PASS=abc12!\n", "abc12!"),
            (".env", "PASSWORD=\"say \\\"open\\\" 123\"\n", "say \"open\" 123"),
            (".env", "ACCOUNT='{\"client\":\"x\",\"client_secret\":\"abcdefgh12345\"}'\n", "abcdefgh12345"),
            (".env", "CHAT_ADDRESS=https://hooks.example.com/services/team/a1B2c3D4e5F6g7H8i9J0k1L2\n", "a1B2c3D4e5F6g7H8i9J0k1L2"),
            (".env", "SLACK_WEBHOOK=https://hooks.example.com/in/short\n", "https://hooks.example.com/in/short"),
            (".env", "FILES=https://files.example.com/a.zip?sig=abcdefgh12345\n", "abcdefgh12345"),
            (".env", "DB=postgres://me:p%40ssword1@host/db\n", "p@ssword1"),
            ("credentials.json", r#"{"user":"me","password":"abcdefgh12345","list":[{"token":"other-secret-1"}]}"#, "abcdefgh12345"),
            ("credentials.json", r#"{"user":"me","password":"abcdefgh12345","list":[{"token":"other-secret-1"}]}"#, "other-secret-1"),
            ("secrets.json", "{ // mine\n \"password\": \"two words 1\", \"a\": 1, }", "two words 1"),
            ("secrets.yaml", "db:\n  password: abcdefgh12345 # old\n", "abcdefgh12345"),
            ("secrets.toml", "[db]\npassword = \"abcdefgh12345\" # old\n", "abcdefgh12345"),
            ("secrets.xml", "<a><password>abcdefgh12345</password></a>", "abcdefgh12345"),
            ("secrets.xml", "<add key=\"Password\" value=\"abcdefgh12345\"/>", "abcdefgh12345"),
            (".netrc", "machine example.com login me password abcdefgh12345\n", "abcdefgh12345"),
            (".npmrc", "//registry.npmjs.org/:_authToken=npm_abcdefgh12345\n", "npm_abcdefgh12345"),
            (".git-credentials", "https://me:abcdefgh12345@github.com\n", "abcdefgh12345"),
        ] {
            let said = learned(name, file).hide(&format!("It says {secret}."));
            assert_eq!(said, "It says [hidden].", "{name}: {file}");
        }
        let wide: Vec<u8> = "\u{feff}TOKEN=abcdefgh12345\r\n".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(learned(".env", wide).hide("abcdefgh12345"), "[hidden]");
    }

    #[test]
    fn no_line_of_a_private_key_is_shown() {
        let lines = ["MIIEvQIBADANBgkqhkiG9w0BAQEFAASC", "Kj8f2LmQ7rT5vX9zB3nC6dE1gH4iJ0kM", "c2hvcnQgZW5k"];
        let body = lines.join("\n");
        let key = format!("-----BEGIN PRIVATE KEY-----\n{body}\n-----END PRIVATE KEY-----\n");
        let google = serde_json::json!({ "type": "service_account", "private_key": key, "client_email": "boat@example.com" });
        for (name, file) in [("service-account.json", google.to_string()), ("service-account.json", serde_json::to_string_pretty(&google).unwrap()), ("server.key", key.clone()), ("server.key", key.replace('\n', "\r\n")), (".env", format!("KEY=\"{key}\"\n")), (".env", format!("KEY=\"{}\"\nB=1\n", key.replace('\n', "\\n")))] {
            let s = learned(name, &file);
            for said in [key.clone(), key.replace('\n', "\\n"), lines[1].into(), file.clone()] {
                let said = s.hide(&said);
                assert!(lines.iter().all(|l| !said.contains(l)), "{name}: {file}\n{said}");
            }
        }
    }
}
