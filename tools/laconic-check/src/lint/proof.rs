// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Proofreading rules, which need no dictionary: common misspellings, a repeated word,
//! spacing around punctuation, a short list of grammar slips and wordy phrases. Each list
//! holds forms that are wrong wherever they appear, so a name, an acronym or a rare word is
//! never a candidate.

use super::{Finding, Fix, RuleId, sentence_start, starts_sentence};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Misspellings with the Australian spelling, contractions that lost their apostrophe and
/// the pronoun 'I' in lower case before an apostrophe. No wrong form is an English word.
const MISSPELLINGS: &[(&str, &str)] = &[
    ("accidently", "accidentally"),
    ("accomodate", "accommodate"),
    ("accomodation", "accommodation"),
    ("accross", "across"),
    ("acheive", "achieve"),
    ("acheived", "achieved"),
    ("acommodate", "accommodate"),
    ("adjustement", "adjustment"),
    ("adn", "and"),
    ("adress", "address"),
    ("adresses", "addresses"),
    ("agressive", "aggressive"),
    ("alot", "a lot"),
    ("ammount", "amount"),
    ("apparant", "apparent"),
    ("appearence", "appearance"),
    ("aquire", "acquire"),
    ("aquired", "acquired"),
    ("arent", "aren't"),
    ("arguement", "argument"),
    ("assesment", "assessment"),
    ("ballance", "balance"),
    ("basicly", "basically"),
    ("beacuse", "because"),
    ("becasue", "because"),
    ("becuase", "because"),
    ("begining", "beginning"),
    ("beleive", "believe"),
    ("beleived", "believed"),
    ("benifit", "benefit"),
    ("benifits", "benefits"),
    ("buisness", "business"),
    ("buisnesses", "businesses"),
    ("bussiness", "business"),
    ("calcuate", "calculate"),
    ("calender", "calendar"),
    ("calulate", "calculate"),
    ("catagory", "category"),
    ("cheif", "chief"),
    ("collegue", "colleague"),
    ("collegues", "colleagues"),
    ("comittee", "committee"),
    ("comming", "coming"),
    ("commitee", "committee"),
    ("committe", "committee"),
    ("competant", "competent"),
    ("completly", "completely"),
    ("concious", "conscious"),
    ("consistant", "consistent"),
    ("correspondance", "correspondence"),
    ("couldnt", "couldn't"),
    ("couldve", "could've"),
    ("curiousity", "curiosity"),
    ("decison", "decision"),
    ("definately", "definitely"),
    ("definatly", "definitely"),
    ("definitly", "definitely"),
    ("desparate", "desperate"),
    ("didnt", "didn't"),
    ("diffrent", "different"),
    ("dissapear", "disappear"),
    ("dissapoint", "disappoint"),
    ("dissapointed", "disappointed"),
    ("doesnt", "doesn't"),
    ("dont", "don't"),
    ("eligable", "eligible"),
    ("embarass", "embarrass"),
    ("embarassed", "embarrassed"),
    ("enviroment", "environment"),
    ("equiptment", "equipment"),
    ("exagerate", "exaggerate"),
    ("excercise", "exercise"),
    ("exellent", "excellent"),
    ("existance", "existence"),
    ("expence", "expense"),
    ("expences", "expenses"),
    ("experiance", "experience"),
    ("explaination", "explanation"),
    ("familar", "familiar"),
    ("febuary", "February"),
    ("finacial", "financial"),
    ("finaly", "finally"),
    ("financal", "financial"),
    ("foriegn", "foreign"),
    ("fourty", "forty"),
    ("freind", "friend"),
    ("garantee", "guarantee"),
    ("gaurd", "guard"),
    ("goverment", "government"),
    ("grammer", "grammar"),
    ("guidence", "guidance"),
    ("hadnt", "hadn't"),
    ("happend", "happened"),
    ("harrass", "harass"),
    ("harrassment", "harassment"),
    ("hasnt", "hasn't"),
    ("havent", "haven't"),
    ("heirarchy", "hierarchy"),
    ("heres", "here's"),
    ("hieght", "height"),
    ("hte", "the"),
    ("i'd", "I'd"),
    ("i'll", "I'll"),
    ("i'm", "I'm"),
    ("i've", "I've"),
    ("immediatly", "immediately"),
    ("incidently", "incidentally"),
    ("independant", "independent"),
    ("inital", "initial"),
    ("insurence", "insurance"),
    ("interupt", "interrupt"),
    ("intresting", "interesting"),
    ("invioce", "invoice"),
    ("isnt", "isn't"),
    ("itll", "it'll"),
    ("ive", "I've"),
    ("knowlege", "knowledge"),
    ("langauge", "language"),
    ("legder", "ledger"),
    ("liablity", "liability"),
    ("liabilty", "liability"),
    ("liason", "liaison"),
    ("libary", "library"),
    ("lisence", "licence"),
    ("maintainance", "maintenance"),
    ("managment", "management"),
    ("millenium", "millennium"),
    ("mispell", "misspell"),
    ("morgage", "mortgage"),
    ("mustnt", "mustn't"),
    ("neccesary", "necessary"),
    ("neccessary", "necessary"),
    ("necessery", "necessary"),
    ("noticable", "noticeable"),
    ("occassion", "occasion"),
    ("occassionally", "occasionally"),
    ("occurance", "occurrence"),
    ("occured", "occurred"),
    ("occurence", "occurrence"),
    ("occuring", "occurring"),
    ("offical", "official"),
    ("oppurtunity", "opportunity"),
    ("orginal", "original"),
    ("paralell", "parallel"),
    ("parliment", "parliament"),
    ("particulary", "particularly"),
    ("payement", "payment"),
    ("persistant", "persistent"),
    ("posession", "possession"),
    ("prefered", "preferred"),
    ("preffered", "preferred"),
    ("priviledge", "privilege"),
    ("probaly", "probably"),
    ("proffesional", "professional"),
    ("pronounciation", "pronunciation"),
    ("publically", "publicly"),
    ("quater", "quarter"),
    ("quaterly", "quarterly"),
    ("realy", "really"),
    ("reccomend", "recommend"),
    ("recievable", "receivable"),
    ("recieve", "receive"),
    ("recieved", "received"),
    ("recieving", "receiving"),
    ("reciept", "receipt"),
    ("recipt", "receipt"),
    ("recomend", "recommend"),
    ("recomended", "recommended"),
    ("reconcilation", "reconciliation"),
    ("refered", "referred"),
    ("refering", "referring"),
    ("refference", "reference"),
    ("relevent", "relevant"),
    ("religous", "religious"),
    ("remeber", "remember"),
    ("remitance", "remittance"),
    ("resistence", "resistance"),
    ("responsability", "responsibility"),
    ("rythm", "rhythm"),
    ("sacrafice", "sacrifice"),
    ("saftey", "safety"),
    ("secratary", "secretary"),
    ("sentance", "sentence"),
    ("seperate", "separate"),
    ("seperated", "separated"),
    ("seperately", "separately"),
    ("shedule", "schedule"),
    ("shouldnt", "shouldn't"),
    ("shouldve", "should've"),
    ("sieze", "seize"),
    ("similiar", "similar"),
    ("sincerly", "sincerely"),
    ("speach", "speech"),
    ("statment", "statement"),
    ("succesful", "successful"),
    ("successfull", "successful"),
    ("sucess", "success"),
    ("sucessful", "successful"),
    ("superanuation", "superannuation"),
    ("supercede", "supersede"),
    ("suprise", "surprise"),
    ("suprised", "surprised"),
    ("taht", "that"),
    ("teh", "the"),
    ("temperture", "temperature"),
    ("tendancy", "tendency"),
    ("thats", "that's"),
    ("theres", "there's"),
    ("theyd", "they'd"),
    ("theyll", "they'll"),
    ("theyre", "they're"),
    ("theyve", "they've"),
    ("thier", "their"),
    ("threshhold", "threshold"),
    ("thsi", "this"),
    ("tommorow", "tomorrow"),
    ("tommorrow", "tomorrow"),
    ("tounge", "tongue"),
    ("transfered", "transferred"),
    ("transfering", "transferring"),
    ("truely", "truly"),
    ("twelth", "twelfth"),
    ("unforseen", "unforeseen"),
    ("unfortunatly", "unfortunately"),
    ("untill", "until"),
    ("usefull", "useful"),
    ("vaccum", "vacuum"),
    ("visable", "visible"),
    ("wasnt", "wasn't"),
    ("wendsday", "Wednesday"),
    ("werent", "weren't"),
    ("weve", "we've"),
    ("whcih", "which"),
    ("wich", "which"),
    ("wierd", "weird"),
    ("wiht", "with"),
    ("witholding", "withholding"),
    ("withold", "withhold"),
    ("wouldnt", "wouldn't"),
    ("wouldve", "would've"),
    ("writting", "writing"),
    ("youd", "you'd"),
    ("youll", "you'll"),
    ("youre", "you're"),
    ("youve", "you've"),
];

/// Words that make a lower-case 'i' before them the pronoun, not an index or a list label.
const AFTER_PRONOUN: &[&str] = &[
    "am", "also", "always", "believe", "can", "cannot", "can't", "could", "did", "didn't", "didnt",
    "do", "don't", "dont", "feel", "get", "got", "had", "have", "hope", "just", "know", "need",
    "never", "really", "said", "saw", "see", "should", "think", "thought", "want", "was", "went",
    "will", "would",
];

/// Words English doubles on purpose ('had had', 'that that', 'very very').
const DOUBLED: &[&str] = &[
    "again", "aye", "blah", "bye", "far", "ha", "had", "hear", "hip", "ho", "knock", "la", "long",
    "many", "more", "much", "na", "never", "no", "now", "oh", "really", "so", "that", "there",
    "tsk", "tut", "very", "well", "win", "yada", "yes",
];

/// The verb each pronoun group takes in place of the one that disagrees with it.
const SINGULAR_VERBS: &[(&str, &str)] = &[
    ("are", "is"),
    ("have", "has"),
    ("do", "does"),
    ("were", "was"),
];
const PLURAL_VERBS: &[(&str, &str)] = &[
    ("is", "are"),
    ("has", "have"),
    ("was", "were"),
    ("does", "do"),
];
/// Words a clause opens after, so the pronoun that follows is its subject.
const CLAUSE_OPENERS: &[&str] = &[
    "and", "but", "because", "so", "then", "when", "while", "whilst", "although", "since",
];
/// Modals no noun shares, unlike 'may', 'might', 'will' and 'can' ('the might of', 'a can of').
const MODALS: &[&str] = &["could", "should", "would", "must"];
/// Count nouns that take 'fewer', not 'less'.
const COUNT_NOUNS: &[&str] = &[
    "accounts",
    "bugs",
    "calls",
    "cases",
    "changes",
    "clients",
    "companies",
    "customers",
    "days",
    "emails",
    "employees",
    "entries",
    "errors",
    "features",
    "files",
    "hours",
    "invoices",
    "items",
    "jobs",
    "lines",
    "meetings",
    "mistakes",
    "options",
    "pages",
    "people",
    "problems",
    "questions",
    "steps",
    "students",
    "tests",
    "things",
    "transactions",
    "users",
    "words",
];
/// What makes 'your' or 'their' before 'to' a slip for 'you're' or 'they're'.
const BEFORE_TO: &[&str] = &[
    "going", "able", "supposed", "allowed", "required", "expected", "likely", "unlikely", "welcome",
];
/// Words that open with a vowel letter and a consonant sound, so they take 'a'.
const CONSONANT_SOUND: &[&str] = &["eu", "ew", "one", "once", "oui"];
/// Words that open with 'u' and a consonant sound.
const YOU_SOUND: &[&str] = &["user", "unit", "union", "unique", "university"];
/// Words that mark a clause as hypothetical, where 'he were' and 'it were' are right.
const HYPOTHETICAL: &[&str] = &[
    "if", "wish", "wishes", "wished", "though", "unless", "whether",
];
/// Words that open with a silent 'h', so they take 'an'.
const SILENT_H: &[&str] = &["hour", "honest", "honour", "honor", "heir"];
/// Words after 'a' that show it is a label ('option a is'), not an article.
const AFTER_LABEL: &[&str] = &[
    "and", "or", "is", "in", "as", "at", "of", "on", "if", "it", "its", "are", "also", "equal",
    "equals",
];

/// Wordy phrases and redundant pairs with the plain form that says the same, from the
/// plain-language table in `skills/laconic-prose/references/style-manual-detail.md` and
/// common Australian business usage. Phrases that the calibration half of the outside corpus
/// shows in ordinary human prose stay out ('in order to', 'prior to', 'has the ability to'):
/// a project file's `[rules]` section can add them.
const WORDY_PHRASES: &[(&str, &str)] = &[
    ("abn number", "ABN"),
    ("absolutely essential", "essential"),
    ("acn number", "ACN"),
    ("added bonus", "bonus"),
    ("adequate number of", "enough"),
    ("advance planning", "planning"),
    ("advance warning", "warning"),
    ("as a consequence of", "because of"),
    ("at the present time", "now"),
    ("at this point in time", "now"),
    ("atm machine", "ATM"),
    ("bas statement", "BAS"),
    ("basic fundamentals", "fundamentals"),
    ("brief summary", "summary"),
    ("close proximity", "proximity"),
    ("collaborate together", "collaborate"),
    ("combine together", "combine"),
    ("completely eliminate", "eliminate"),
    ("consensus of opinion", "consensus"),
    ("despite the fact that", "although"),
    ("due to the fact that", "because"),
    ("each and every", "each"),
    ("end result", "result"),
    ("exact same", "same"),
    ("final conclusion", "conclusion"),
    ("final outcome", "outcome"),
    ("first and foremost", "first"),
    ("for the purpose of", "for"),
    ("free gift", "gift"),
    ("future plans", "plans"),
    ("general consensus", "consensus"),
    ("give consideration to", "consider"),
    ("in close proximity to", "near"),
    ("in excess of", "more than"),
    ("in light of the fact that", "because"),
    ("in spite of the fact that", "although"),
    ("in the amount of", "for"),
    ("in the event that", "if"),
    ("in the near future", "soon"),
    ("joint collaboration", "collaboration"),
    ("made a decision", "decided"),
    ("make a decision", "decide"),
    ("make an application", "apply"),
    ("makes a decision", "decides"),
    ("making a decision", "deciding"),
    ("merge together", "merge"),
    ("new innovation", "innovation"),
    ("on a daily basis", "daily"),
    ("on a monthly basis", "monthly"),
    ("on a regular basis", "regularly"),
    ("on a weekly basis", "weekly"),
    ("on an annual basis", "annually"),
    ("owing to the fact that", "because"),
    ("past experience", "experience"),
    ("past history", "history"),
    ("pin number", "PIN"),
    ("provide assistance with", "help with"),
    ("refer back", "refer"),
    ("repeat again", "repeat"),
    ("reply back", "reply"),
    ("return back", "return"),
    ("revert back", "revert"),
    ("subsequent to", "after"),
    ("sum total", "total"),
    ("tfn number", "TFN"),
    ("true fact", "fact"),
    ("unexpected surprise", "surprise"),
    ("until such time as", "until"),
    ("with regard to", "about"),
];

fn misspellings() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    MAP.get_or_init(|| MISSPELLINGS.iter().copied().collect())
}

/// Phrases as their words with the plain form, by first word.
type Phrases = HashMap<&'static str, Vec<(Vec<&'static str>, &'static str)>>;

/// Each wordy phrase as its words, by its first word, longest phrase first.
fn wordy_phrases() -> &'static Phrases {
    static MAP: OnceLock<Phrases> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map = Phrases::new();
        for &(phrase, plain) in WORDY_PHRASES {
            let words: Vec<&str> = phrase.split(' ').collect();
            map.entry(words[0]).or_default().push((words, plain));
        }
        for phrases in map.values_mut() {
            phrases.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        }
        map
    })
}

/// A word of the masked paragraph: where it starts and ends, and its text in lower case with
/// a straight apostrophe.
struct Word {
    start: usize,
    end: usize,
    text: String,
}

/// The words of `chars`. An apostrophe between 2 letters belongs to its word.
fn words(chars: &[char]) -> Vec<Word> {
    let letter = |k: usize| chars.get(k).is_some_and(|c| c.is_alphabetic());
    let mut out = Vec::new();
    let mut k = 0;
    while k < chars.len() {
        if !letter(k) {
            k += 1;
            continue;
        }
        let start = k;
        while k < chars.len()
            && (letter(k) || (matches!(chars[k], '\'' | '\u{2019}') && letter(k + 1)))
        {
            k += 1;
        }
        let text = chars[start..k]
            .iter()
            .flat_map(|c| c.to_lowercase())
            .map(|c| if c == '\u{2019}' { '\'' } else { c })
            .collect();
        out.push(Word {
            start,
            end: k,
            text,
        });
    }
    out
}

/// Whether `next` follows `word` after exactly one space.
fn follows(chars: &[char], word: &Word, next: &Word) -> bool {
    next.start == word.end + 1 && chars[word.end] == ' '
}

/// Runs the proofreading rules over a joined paragraph: `masked` for the words, and `chars`,
/// the same text before masking, to tell a real space from a blanked span.
pub(super) fn check(masked: &[char], chars: &[char], findings: &mut Vec<Finding>) {
    let words = words(masked);
    let mut push = |rule: RuleId, at: usize, message: String, fix: Option<Fix>| {
        findings.push(Finding {
            line: 0,
            column: at + 1,
            rule: rule.into(),
            message,
            fix,
        });
    };
    check_spelling(masked, &words, &mut push);
    check_repeats(masked, chars, &words, &mut push);
    check_spacing(masked, chars, &mut push);
    check_grammar(masked, &words, &mut push);
    check_wordy(masked, &words, &mut push);
}

type Push<'a> = dyn FnMut(RuleId, usize, String, Option<Fix>) + 'a;

fn check_spelling(masked: &[char], words: &[Word], push: &mut Push) {
    for (n, word) in words.iter().enumerate() {
        let raw = &masked[word.start..word.end];
        // An acronym or a name is not a spelling choice, and a word joined to digits, a
        // hyphen, an underscore, a path or a file extension is an identifier.
        let acronym = raw.len() > 1 && raw.iter().all(|c| c.is_uppercase());
        let name = raw[0].is_uppercase() && !starts_sentence(masked, word.start);
        let joined = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/' | '\\' | '@');
        let bare = !(word.start > 0 && joined(&masked[word.start - 1]))
            && !masked.get(word.end).is_some_and(joined)
            && !(masked.get(word.end) == Some(&'.')
                && masked.get(word.end + 1).is_some_and(|c| c.is_alphabetic()));
        if acronym || name || !bare {
            continue;
        }
        let len = word.end - word.start;
        if let Some(right) = misspellings().get(word.text.as_str()) {
            if !raw.iter().copied().eq(right.chars()) {
                push(
                    RuleId::Misspelling,
                    word.start,
                    format!("'{}': write '{right}'", word.text),
                    Fix::cased(masked, word.start, len, right),
                );
            }
        } else if raw == ['i']
            && words.get(n + 1).is_some_and(|next| {
                follows(masked, word, next) && AFTER_PRONOUN.contains(&next.text.as_str())
            })
        {
            push(
                RuleId::Misspelling,
                word.start,
                "'i': the pronoun is 'I'".into(),
                Fix::of(masked, word.start, 1, "I".into()),
            );
        }
    }
}

fn check_repeats(masked: &[char], chars: &[char], words: &[Word], push: &mut Push) {
    let mut n = 1;
    while n < words.len() {
        let (first, second) = (&words[n - 1], &words[n]);
        n += 1;
        // Two capitals are a name (Wagga Wagga), and a capital after a lower-case word opens
        // one ('a A$50 million threshold'); one letter other than 'a' is a label; a
        // hyphen makes the second word part of a compound ('add to to-do lists').
        let name = masked[second.start].is_uppercase();
        let label = first.end - first.start == 1 && first.text != "a";
        if first.text != second.text
            || !follows(chars, first, second)
            || name
            || label
            || masked.get(second.end) == Some(&'-')
            || DOUBLED.contains(&first.text.as_str())
        {
            continue;
        }
        let kept: String = masked[first.start..first.end].iter().collect();
        push(
            RuleId::RepeatedWord,
            second.start,
            format!("'{} {}': repeated word", first.text, second.text),
            Fix::of(masked, first.start, second.end - first.start, kept),
        );
        // A third copy is the same slip.
        n += 1;
    }
}

fn check_spacing(masked: &[char], chars: &[char], push: &mut Push) {
    // Text the mask blanked reads as spaces, so a character counts only where both agree.
    let text = |k: usize| chars[k] == masked[k] && chars[k] != ' ';
    let letter = |k: usize| chars.get(k).is_some_and(|c| c.is_alphabetic()) && text(k);
    // The gap after a list, quote or heading marker is layout.
    let marker = |c: &char| c.is_whitespace() || c.is_ascii_digit() || "-*+>#.)".contains(*c);
    let mut k = 1;
    while k < chars.len() {
        if chars[k] != ' ' {
            // 'late,and', not the coordinates 'x,y'.
            let word_before = chars[k - 1] == ' ' || (k > 1 && letter(k - 1) && letter(k - 2));
            if chars[k] == ',' && text(k) && word_before && letter(k + 1) && letter(k + 2) {
                push(
                    RuleId::Spacing,
                    k,
                    "no space after a comma".into(),
                    Fix::of(chars, k, 1, ", ".into()),
                );
            }
            k += 1;
            continue;
        }
        let after = k + chars[k..].iter().take_while(|c| **c == ' ').count();
        let (before, next) = (chars[k - 1], chars.get(after).copied().unwrap_or(' '));
        let closes = matches!(next, ',' | ';' | ':' | '!' | '?' | '.')
            && before.is_alphanumeric()
            && (matches!(next, ',' | ';')
                || chars.get(after + 1).is_none_or(|c| c.is_whitespace()));
        // Spaces after a colon, a digit or a table pipe are layout.
        let prose = (before.is_alphabetic() || matches!(before, '.' | '!' | '?' | ',' | ';'))
            && next.is_alphabetic();
        if text(k - 1) && after < chars.len() && text(after) {
            if closes {
                push(
                    RuleId::Spacing,
                    k,
                    format!("space before '{next}'"),
                    Fix::of(chars, k, after - k, String::new()),
                );
            } else if after - k > 1 && prose && !chars[..k].iter().all(marker) {
                push(
                    RuleId::Spacing,
                    k,
                    format!("{} spaces between words; write one", after - k),
                    Fix::of(chars, k, after - k, " ".into()),
                );
            }
        }
        k = after;
    }
}

/// The subject pronoun's verb, if `verb` disagrees with it.
fn agreeing(pronoun: &str, verb: &str) -> Option<&'static str> {
    let verbs = match pronoun {
        "he" | "she" | "it" => SINGULAR_VERBS,
        "they" | "we" | "you" => PLURAL_VERBS,
        _ => return None,
    };
    verbs.iter().find(|(wrong, _)| *wrong == verb).map(|v| v.1)
}

/// The article `word` takes, if it is not `article`: 'an' before a vowel sound, 'a' before a
/// consonant sound. `None` when the spelling does not settle the sound.
fn article_for(article: &str, word: &str, lower: bool, upper: bool) -> Option<&'static str> {
    let mut letters = word.chars();
    let (first, second) = (letters.next()?, letters.next()?);
    let vowel = |c: char| "aeiou".contains(c);
    let silent_h = SILENT_H.iter().any(|h| word.starts_with(h));
    let consonant_sound = CONSONANT_SOUND.iter().any(|c| word.starts_with(c));
    match article {
        "a" if silent_h => Some("an"),
        "a" if "aeio".contains(first)
            && !consonant_sound
            && !(lower && AFTER_LABEL.contains(&word)) =>
        {
            Some("an")
        }
        // 'an EU survey' spells its letters out.
        "an" if !upper && (consonant_sound || YOU_SOUND.contains(&word)) => Some("a"),
        // A lower-case consonant then a vowel is a word, not an initialism such as 'an MP'.
        "an" if lower && !vowel(first) && first != 'h' && vowel(second) && word.len() > 2 => {
            Some("a")
        }
        _ => None,
    }
}

fn check_grammar(masked: &[char], words: &[Word], push: &mut Push) {
    let text = |n: usize| words.get(n).map_or("", |w| w.text.as_str());
    // Whether the `len` words from `n` each follow the last after one space.
    let chain = |n: usize, len: usize| {
        (n + 1..n + len).all(|m| m < words.len() && follows(masked, &words[m - 1], &words[m]))
    };
    // Flags the `len` words from `at`, quoting the `context` words from `n` that show the slip.
    let mut advise = |n: usize, context: usize, at: usize, len: usize, new: &str| {
        let (start, end) = (words[at].start, words[at + len - 1].end);
        let quoted: String = masked[words[n].start..words[n + context - 1].end]
            .iter()
            .collect();
        let fix = Fix::cased(masked, start, end - start, new);
        let new = fix.as_ref().map_or(new, |f| f.new.as_str()).to_owned();
        push(
            RuleId::Grammar,
            start,
            format!("'{quoted}': write '{new}' (advisory)"),
            fix,
        );
    };
    for (n, word) in words.iter().enumerate() {
        let (a, b, c) = (word.text.as_str(), text(n + 1), text(n + 2));
        let raw = &masked[word.start..word.end];
        // The pronoun is a subject where a clause opens, and 'were' is right after 'if'.
        let opens_clause = || {
            let sentence = sentence_start(masked, word.start);
            let earlier = || words[..n].iter().rev().take_while(|w| w.start >= sentence);
            let opener = earlier().next().map_or("", |w| w.text.as_str());
            let after_break = starts_sentence(masked, word.start)
                || masked[..word.start]
                    .iter()
                    .rev()
                    .find(|c| !c.is_whitespace())
                    .is_some_and(|c| matches!(c, ',' | ';'));
            (after_break || CLAUSE_OPENERS.contains(&opener))
                && !earlier().any(|w| HYPOTHETICAL.contains(&w.text.as_str()))
        };
        // 'IT are' names a department.
        let acronym = raw.len() > 1 && raw.iter().all(|c| c.is_uppercase());
        if MODALS.contains(&a) && b == "of" && c != "course" && chain(n, 2) {
            advise(n, 2, n, 2, &format!("{a} have"));
        } else if MODALS.contains(&a) && matches!(b, "has" | "had") && c == "been" && chain(n, 3) {
            advise(n, 3, n, 3, &format!("{a} have been"));
        } else if let Some(verb) =
            agreeing(a, b).filter(|_| !acronym && chain(n, 2) && opens_clause())
        {
            advise(n, 2, n, 2, &format!("{a} {verb}"));
        } else if matches!(a, "a" | "an") && chain(n, 2) {
            let next = &words[n + 1];
            let next = &masked[next.start..next.end];
            let (lower, upper) = (
                next.iter().all(|c| c.is_lowercase()),
                next.iter().all(|c| c.is_uppercase()),
            );
            // A capital 'A' inside a sentence is a label ('Plan A is').
            let article = raw[0].is_lowercase() || starts_sentence(masked, word.start);
            if let Some(right) = article_for(a, b, lower, upper).filter(|_| article) {
                advise(n, 2, n, 1, right);
            }
        } else if matches!(a, "your" | "their") && chain(n, 2) {
            let ends = masked[words[n + 1].end..]
                .iter()
                .find(|c| !c.is_whitespace())
                .is_none_or(|c| matches!(c, '.' | '!' | ',' | ';'));
            if (BEFORE_TO.contains(&b) && c == "to" && chain(n, 3))
                || (a == "your" && b == "welcome" && ends)
            {
                advise(n, 2, n, 1, if a == "your" { "you're" } else { "they're" });
            }
        } else if a == "less" && COUNT_NOUNS.contains(&b) && chain(n, 2) {
            advise(n, 2, n, 1, "fewer");
        } else if matches!(a, "each" | "either" | "neither") && b == "of" && chain(n, 5) {
            let verb = SINGULAR_VERBS.iter().find(|v| v.0 == text(n + 4));
            let determiner = matches!(c, "the" | "these" | "those" | "our" | "your" | "their");
            // 'Which one of the options are you taking?' inverts a plural subject.
            let question = matches!(text(n + 5), "you" | "we" | "they" | "there");
            if let Some(verb) =
                verb.filter(|_| determiner && text(n + 3).ends_with('s') && !question)
            {
                advise(n, 5, n + 4, 1, verb.1);
            }
        }
    }
}

fn check_wordy(masked: &[char], words: &[Word], push: &mut Push) {
    let mut n = 0;
    while n < words.len() {
        let matched = wordy_phrases()
            .get(words[n].text.as_str())
            .and_then(|phrases| {
                phrases.iter().find(|(phrase, _)| {
                    phrase.iter().enumerate().all(|(m, part)| {
                        words.get(n + m).is_some_and(|w| w.text == *part)
                            && (m == 0 || follows(masked, &words[n + m - 1], &words[n + m]))
                    })
                })
            });
        let Some((phrase, plain)) = matched else {
            n += 1;
            continue;
        };
        let (start, end) = (words[n].start, words[n + phrase.len() - 1].end);
        push(
            RuleId::WordyPhrase,
            start,
            format!("'{}': '{plain}' says the same (advisory)", phrase.join(" ")),
            Fix::cased(masked, start, end - start, plain),
        );
        n += phrase.len();
    }
}

#[cfg(test)]
mod tests;
