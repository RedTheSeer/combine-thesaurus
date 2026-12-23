//! Says what an invented word means. The second word decides what sort of thing it is, the first decides what's odd about it.
use crate::{db::{Sense, Word}, pair::best_sense, sound::Ph};
use alloc::{format, string::String, vec::Vec};

pub struct Meaning { pub pos: u8, pub def: String, pub ex: String }

// In every line: {y} the second word, {ay} the same with a/an if it takes one, {x}/{ax} the first word likewise,
// {ing} the first word as an -ing, {gy}/{gx} the opening of their dictionary meanings, {w}/{aw} the new word.
// Capitals are added afterwards.
type Lines = &'static [&'static str];

// what's odd about it, when the first word is a thing, a describing word, or something you do
const THING: Lines = &[
    "{ay} with {ax} hidden inside it", "{ay} that smells faintly of {x}", "{ay} brought on by {ax}", "{ay} that turns into {ax} if you look away",
    "{ay} held together by {ax}", "{ay} you can only get by giving up {ax}", "{gy}, only with {ax} in charge", "{gy}, ruined by {ax}", "{gy}, improved by {ax}",
    "{gy}, with {ax} where the point should be", "{ay} nobody mentions in front of {ax}", "{ay} mistaken for {ax} in bad light",
];
const TRAIT: Lines = &[
    "{ay} that started out normal and went {x}", "{ay} so {x} that people cross the road", "{ay} that is {x} on purpose", "{ay}, but {gx}", "{gy}, gone {x}",
    "{gy}, only {x}", "{ay} that is only {x} after dark", "{ay} more {x} than anyone asked for", "{ay} that pretends not to be {x}",
];
const DOING: Lines = &[
    "{ay} that makes you {x}", "{ay} that won’t stop {ing}", "{ay} you find while {ing}", "{ay} left over from too much {ing}", "{gy}, interrupted by {ing}",
    "{gy}, with added {ing}", "{ay} that only counts if you {x} first", "{ay} with a bad habit of {ing}",
];
struct Sort { kinds: &'static [u8], thing: Lines, trait_: Lines, doing: Lines, used: Lines }
const SORTS: &[Sort] = &[
    Sort { kinds: &[18], // people
        thing: &["{ay} who can’t go a day without {ax}", "{ay} you only ring about {ax}", "the kind of {y} who brings {ax} to a wedding", "{ay} who lost everything to {ax}", "{ay} raised on nothing but {x}", "{ay} who swears they’ve never seen {ax}"],
        trait_: &["{ay} whose whole personality is being {x}", "{ay} who is {x} for a living", "{ay} who went {x} and never came back", "{ay} who is only {x} when watched"],
        doing: &["{ay} who can’t stop {ing}", "{ay} banned from three pubs for {ing}", "{ay} who will {x} if you ask nicely", "{ay} who learned to {x} from a book"],
        used: &["Every family has {aw}. Ours is Uncle Keith.", "“I’m not {aw},” he said, being one.", "She married {aw} and got what she paid for.", "You don’t apply to be {aw}. Someone hands you the coat.", "The {w} was back on the corner by six, bold as brass.", "I’ve met {aw} before. Count your spoons.", "He’d been {aw} since school, and school had noticed.", "My mother always wanted {aw} in the family, right up until she got one.", "Two coppers and {aw} walked in, and only the coppers looked nervous."] },
    Sort { kinds: &[5], // animals
        thing: &["{ay} that lives on {x}", "{ay} trained to find {ax}", "{ay} kept as a pet by people who’ve had enough of {x}", "{ay} with the soul of {ax}", "{ay} that nests in {x}"],
        trait_: &["{ay} too {x} for the zoo", "{ay} bred to be {x}", "a rare {x} cousin of the {y}"],
        doing: &["{ay} that only comes out to {x}", "{ay} you can hear {ing} at night", "{ay} that will {x} if cornered"],
        used: &["Something had been at the bins, and it wasn’t a fox. It was {aw}.", "The {w} looked at me like I owed it money.", "Never feed {aw}. It’ll tell the others.", "There’s {aw} under the shed and we’ve agreed to live with it.", "He’d named the {w} Susan, and Susan bit.", "You could hear the {w} breathing through the letterbox.", "The vet took one look and said, “That’s {aw}. Cash only.”", "{aw} sat on the bonnet all night, thinking."] },
    Sort { kinds: &[13], // food
        thing: &["{ay} served with {ax} on the side", "{ay} made from {x} by someone who’d run out of everything else", "{ay} eaten after {ax}", "{ay} with a strong taste of {x}"],
        trait_: &["{ay} that has gone {x} at the back of the fridge", "{ay} so {x} you have to eat it standing up"],
        doing: &["{ay} you eat while {ing}", "{ay} that makes you {x} by the second bite"],
        used: &["He put {w} on toast and called it dinner.", "Nan’s {w} could strip a door.", "“Is this {w}?” he asked, too late.", "The café did {w} on Thursdays, for its sins.", "The kitchen still stank of {w} at Easter.", "She ate {w} straight from the tin, looking me dead in the eye.", "Grandad swore by {w}, and then he died.", "They brought out the {w} last, once the doors were locked."] },
    Sort { kinds: &[12, 16], // feelings
        thing: &["the {y} that comes over you when you see {ax}", "the {y} you get an hour after {ax}", "{y} for {ax} you never had", "the private {y} of losing {ax}"],
        trait_: &["{y} of the {x} kind", "{y} that feels {x} going in and worse coming out", "the {y} that hits when things turn {x}"],
        doing: &["the {y} that comes from {ing} in public", "the {y} you feel just before you {x}", "{y} that can only be cured by {ing}"],
        used: &["{w} hit her on the stairs, halfway between floors.", "He felt a small, hot spike of {w} and blamed the soup.", "There was {w} in it, under the politeness.", "It wasn’t love. It was {w}, wearing love’s coat.", "The {w} came back every year, around the clocks changing.", "She’d packed for sadness and got {w} instead.", "He drove home with the radio off and the {w} on.", "You could have bottled the {w} in that kitchen and sold it."] },
    Sort { kinds: &[7, 9, 26, 24], // qualities, ideas, states
        thing: &["{ay} caused by living too near {ax}", "{ay} only {ax} can cure", "{ay} you inherit along with {ax}", "the {y} of anyone who has met {ax}"],
        trait_: &["{ay} that goes {x} if you leave it", "{y} at its most {x}", "{ay} that looks {x} from the outside"],
        doing: &["{ay} you slip into while {ing}", "{ay} that comes of {ing} alone", "{ay} you can {x} your way out of"],
        used: &["The house had fallen into {w}, and so had he.", "Doctors have no word for it. She calls it {w}.", "It started as tiredness and ended as {w}.", "You could see the {w} on him from across the car park.", "Three generations of {w}, and not one of them would see a doctor.", "They tried to sell the flat with the {w} still in it.", "{w} runs in the family, like the ears.", "By spring the {w} had spread to the good chairs."] },
    Sort { kinds: &[10], // words, songs, messages
        thing: &["{ay} about {ax}, told by someone who wasn’t there", "{ay} addressed to {ax}", "{ay} that keeps coming back to {ax}", "{ay} with {ax} between the lines", "{ay} you’d only share with {ax}"],
        trait_: &["{ay} that sounds {x} read aloud", "{ay} in a {x} voice", "{ay} too {x} to finish"],
        doing: &["{ay} you mutter while {ing}", "{ay} that makes the whole room {x}", "{ay} meant to stop you {ing}"],
        used: &["She left {aw} on the answerphone and moved to Slough.", "Nobody clapped after the {w}. Nobody dared.", "He’d been working on {aw} since the divorce.", "It began as a joke and came out as {aw}.", "There was {aw} scratched into the bus shelter, spelt perfectly.", "The letter was four pages of {w} and a tenner.", "She read the {w} twice, then burned it in the sink.", "He does {aw} at every funeral, asked or not.", "The radio played {aw}, and the whole kitchen went quiet."] },
    Sort { kinds: &[4, 11, 22, 19], // things that happen
        thing: &["{ay} that ends in {ax}", "{ay} held in honour of {ax}", "{ay} nobody survives without {ax}", "{ay} that starts because of {ax} and carries on out of spite"],
        trait_: &["{ay} that gets {x} by about nine o’clock", "{ay} done in the most {x} way possible", "{ay} that was {x} from the start"],
        doing: &["{ay} that is mostly {ing}", "{ay} where everyone ends up {ing}", "{ay} called off because of {ing}"],
        used: &["There was {aw} in the car park and three people filmed it.", "The {w} lasted eleven minutes and cost her the deposit.", "After the {w}, nobody could look at the vicar.", "You’ve not lived till you’ve been through {aw} in Swindon.", "We don’t discuss the {w}, and we don’t go back to that Harvester.", "It was meant to be a christening. It was {aw}.", "They held {aw} in the scout hut and never got the smell out.", "The insurance didn’t cover {w}. She’d checked twice."] },
    Sort { kinds: &[6, 21, 25, 17], // objects
        thing: &["{ay} you only bring out for {ax}", "{ay} made to hold {ax}", "{ay} with {ax} jammed in the works", "{ay} that came free with {ax}", "{ay} designed by {ax}, by the look of it"],
        trait_: &["{ay} that goes {x} when it rains", "{ay} sold as {x} and returned as broken"],
        doing: &["{ay} for {ing} with", "{ay} that breaks the moment you {x}", "{ay} you hide behind while {ing}"],
        used: &["There’s {aw} in the drawer with the batteries and the takeaway menus.", "She hit him with the {w}, which was at least the right tool.", "He’d paid forty quid for {aw} with a bit missing.", "The {w} came with instructions, all of them wrong.", "Someone had left {aw} on the back seat, still warm.", "The {w} hummed all night, and it wasn’t plugged in.", "He won {aw} in a raffle and has never known peace since.", "She kept the {w} by the bed, just in case of Derek."] },
    Sort { kinds: &[15, 28, 14], // places, times, crowds
        thing: &["{ay} that belongs to {ax}", "{ay} remembered only for {ax}", "{ay} with more {x} than it knows what to do with"],
        trait_: &["{ay} that felt {x} at the time", "{ay} that is {x} all year round"],
        doing: &["{ay} set aside for {ing}", "{ay} you can’t get through without {ing}"],
        used: &["They met in the {w}, as people do.", "It was all {w} and no buses.", "I spent {aw} waiting for him and I’d like it back.", "You can’t park in the {w}. People have tried.", "The {w} went on for miles, and so did he.", "She was born in {aw} and never quite left.", "There’s {aw} behind the bingo hall that isn’t on any map."] },
    Sort { kinds: &[8, 20, 27], // bodies, plants, stuff
        thing: &["{y} that grows where {ax} used to be", "{y} scraped off {ax}", "{y} with {ax} stuck in it"],
        trait_: &["{y} that has turned {x} overnight", "{y} that is {x} to the touch"],
        doing: &["{y} you come up in from {ing}", "{y} that gets everywhere when you {x}"],
        used: &["He came in from the garden covered in {w}.", "Don’t touch it. That’s {w}.", "She scrubbed for an hour and still found {w} under her nails.", "There was {w} in the bath and nobody owning up.", "The walls were sweating {w} by August.", "He kept a jar of {w} on the windowsill and talked to it.", "The dog rolled in {w}, and that was the end of the sofa."] },
];
const ANY_USED: Lines = &["“That’s not a compliment,” she said. “That’s {aw}.”", "There’s a word for that, and it’s {w}.", "He called it art. The neighbours called it {aw}.", "You can’t put {aw} on a form, but I tried.", "The whole street knew about the {w}.", "My sister’s got {aw} in the airing cupboard. We don’t talk about it.", "The police report just said “{w}”, underlined."];

// these lean on the first word too, so they rarely come out the same twice
const PAIRED: Lines = &["We’d ordered {ax}. We got {aw}.", "“Is that {ax}?” “No, love. That’s {aw}.”", "First {ax}, then {aw}, then the police.", "Anyone can manage {ax}. {aw} takes practice.", "I could have lived with {ax}. The {w} was another matter.",
    "He came looking for {ax} and left with {aw}.", "She told the insurance it was {ax}. It was {aw}.", "It says {x} on the label, but that’s {aw}.", "Mum blamed {x}. I blamed the {w}.", "Take away {ax} and all you’ve got is {aw}."];
const LIKE_THING: Lines = &["{y}, with {ax} lurking behind it", "so {y} it brings on {ax}", "{y} in the way {ax} is, which is to say badly", "{gy}, usually because of {ax}", "{y} until {ax} turns up", "{y}, as if by {ax}"];
const LIKE_TRAIT: Lines = &["{y} and {x} at once, and not sorry", "{x} on the surface, {y} underneath", "{y} in a {x} sort of way", "too {x} to be properly {y}", "{gy}, but {x} with it"];
const LIKE_DOING: Lines = &["{y} from too much {ing}", "{y} enough to make you {x}", "{gy}, while {ing}", "{y} only when {ing}"];
const LIKE_USED: Lines = &["It was a {w} sort of morning, with rain in it.", "She gave me a {w} look and shut the door.", "Too {w} for church, not {w} enough for the pub.", "He went a bit {w} after the operation.", "The light through the curtains was thin and {w}.", "“You look {w},” Mum said, and got the thermometer.", "Everything about the hotel was {w}, down to the soap.", "He had {aw} way of closing doors.", "The baby came out {w} and stayed that way.", "“It’s not haunted,” the estate agent said. “It’s just {w}.”", "Her voice went {w} on the last word.", "The moon was up, looking {w} about it.", "Dad’s driving was {w} at best.", "I like my men {w} and my tea the same.", "The sea was flat, grey and {w}.", "It’s hard to stay {w} in a paddling pool.", "The soup was {w}. The company was worse.", "He smiled, and it was the most {w} thing I’d ever seen.", "They’d painted the nursery a {w} sort of green.", "Everyone was {w} by midnight except the priest.", "She signed the divorce papers feeling {w} and slightly hungry."];

const DO_THING: Lines = &["to {y} because of {ax}", "to {y} as though {ax} were watching", "to {y} until there’s nothing left but {x}", "to {y} at {ax} and mean it", "to {y} with {ax} in your mouth"];
const DO_TRAIT: Lines = &["to {y} in a {x} way", "to {y} until everything goes {x}", "to {y} in order to seem {x}", "to {y} because you feel {x}"];
const DO_DOING: Lines = &["to {y} and {x} in one go", "to {y} when you were meant to {x}", "to {y} so hard that you {x}", "to {y} between bouts of {ing}"];
const DO_USED: Lines = &["“Don’t you dare {w} in here,” said Mum.", "She could {w} for England.", "He started to {w}, and the whole bus moved seats.", "We used to {w} every Sunday, before the fire.", "You can’t just {w} your way out of a parking fine.", "I saw him {w} once. I’ve never eaten soup since.", "Nobody taught her to {w}. She just stood up and did it.", "If you’re going to {w}, do it outside.", "The cat began to {w} at three in the morning.", "He’d promised not to {w} at the wedding.", "It takes two to {w}, and one of them has to be sober.", "I didn’t mean to {w}. It was the lighting.", "They {w} for a living, somewhere outside Swindon.", "The doctor told him to {w} twice a day, with food.", "You could hear the neighbours {w} through the wall."];

fn ing(v: &str) -> String {
    let b = v.as_bytes();
    let n = b.len();
    let vow = |c: u8| b"aeiou".contains(&c);
    if v.ends_with("ie") { return format!("{}ying", &v[..n - 2]) }
    if v.ends_with('e') && !v.ends_with("ee") && !v.ends_with("ye") && !v.ends_with("oe") { return format!("{}ing", &v[..n - 1]) }
    let short = n >= 3 && !vow(b[n - 1]) && !b"wxy".contains(&b[n - 1]) && vow(b[n - 2]) && !vow(b[n - 3]);
    if short && b[..n - 2].iter().filter(|c| vow(**c) || **c == b'y').count() == 0 { return format!("{}{}ing", v, &v[n - 1..]) }
    format!("{v}ing")
}
/// The first clause of a dictionary meaning, if it's short and reads on its own.
fn gist(s: &Sense) -> Option<String> {
    let (mut o, mut deep) = (String::new(), 0);
    for c in s.def.get().chars() { match c { '(' => deep += 1, ')' => deep -= 1, ';' | ':' if deep == 0 => break, c if deep == 0 => if c != ' ' || !o.ends_with(' ') { o.push(c) }, _ => {} } }
    let o = String::from(o.trim().trim_end_matches(',').trim());
    let fits = (10..=62).contains(&o.len()) && !o.contains(" or ") && !o.contains('"') && !o.contains("etc");
    let starts = |l: &[&str]| l.iter().any(|p| o.starts_with(p));
    let reads = if s.pos == 0 { starts(&["a ", "an ", "the ", "any "]) } else { !starts(&["of ", "being ", "used "]) && !o.contains(',') };
    if fits && reads { Some(o) } else { None }
}
fn a(word: &str, vowel: bool, count: bool) -> String { if !count { String::from(word) } else if vowel { format!("an {word}") } else { format!("a {word}") } }
fn pick<'a>(t: &Word<'a>, va: &[u8], vb: &[u8]) -> Sense<'a> { t.sense(best_sense(t, va, vb, 0.05, false).map_or(0, |s| s.0)) }
fn hash(s: &str) -> usize { s.bytes().fold(2166136261u32, |h, c| (h ^ c as u32).wrapping_mul(16777619)) as usize }

pub fn write(x: &Word, y: &Word, w: &str, va: &[u8], vb: &[u8], ph: &[Ph], said: &mut Vec<&'static str>) -> Meaning {
    let (sx, sy) = (pick(x, va, vb), pick(y, va, vb));
    let begins = |t: &Word| crate::sound::parse(t.ipa).first().map_or_else(|| b"aeiou".contains(&t.w.as_bytes()[0]), |p| p.vowel);
    let sort = SORTS.iter().find(|s| s.kinds.contains(&sy.kind));
    let by = |t: Lines, r: Lines, d: Lines| match sx.pos { 1 => d, 2 => r, _ => t };
    // its own kind of meaning first, twice over, then the ones that suit anything
    let (mut defs, mut uses): (Vec<&'static str>, Vec<&'static str>) = (Vec::new(), Vec::new());
    match sy.pos {
        1 => { defs.extend(by(DO_THING, DO_TRAIT, DO_DOING)); uses.extend(DO_USED) }
        2 => { defs.extend(by(LIKE_THING, LIKE_TRAIT, LIKE_DOING)); uses.extend(LIKE_USED) }
        _ => {
            if let Some(s) = sort { defs.extend(by(s.thing, s.trait_, s.doing)); uses.extend(s.used); }
            let person = sy.kind == 18;
            defs.extend(by(THING, TRAIT, DOING).iter().filter(|l| !person || l.starts_with("{gy}") || l.starts_with("{ay},")));
            uses.extend(ANY_USED);
            if sx.pos == 0 { uses.extend(PAIRED) }
        }
    }
    let (gx, gy) = (gist(&sx), gist(&sy));
    defs.retain(|l| (gx.is_some() || !l.contains("{gx}")) && (gy.is_some() || !l.contains("{gy}")) && !said.contains(l));
    uses.retain(|l| !said.contains(l));
    if !y.count && sy.pos == 0 { uses.retain(|l| !l.contains("the {w}") && !l.contains("The {w}")) }
    // a word keeps its meaning: the same invention always gets the same line
    let h = hash(w);
    let (d, u) = (defs[h % defs.len()], uses[(h / 977) % uses.len()]);
    said.push(d);
    said.push(u);
    let fill = |l: &str| {
        let mut o = String::from(l);
        for (k, v) in [("{gy}", gy.clone().unwrap_or_default()), ("{gx}", gx.clone().unwrap_or_default()), ("{ay}", a(y.w, begins(y), y.count)), ("{y}", String::from(y.w)),
            ("{ax}", a(x.w, begins(x), x.count)), ("a {x}", a(x.w, begins(x), true)), ("{x}", String::from(x.w)), ("{ing}", ing(x.w)),
            ("{aw}", a(w, ph.first().is_some_and(|p| p.vowel), y.count)), ("a {w}", a(w, ph.first().is_some_and(|p| p.vowel), true)), ("{w}", String::from(w))] { o = o.replace(k, &v) }
        // a capital at the start of each sentence
        let mut out = String::new();
        let mut start = true;
        for c in o.chars() {
            if start && c.is_alphabetic() { out.extend(c.to_uppercase()); start = false } else { out.push(c) }
            if matches!(c, '.' | '?' | '!') { start = true }
        }
        out
    };
    Meaning { pos: sy.pos, def: fill(d), ex: fill(u) }
}
