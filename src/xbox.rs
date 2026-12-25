//! Xbox 360 and Xbox One achievements, from github.com/prashantkhandelwal/XBoxAchievements.
//! The list of games ships with the app, so searching works offline; one file is fetched per import.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use link::Found;

/// One "360/slug" or "One/slug" per line.
const GAMES: &str = include_str!("../assets/xbox.txt");
/// Pinned, so the files always match the list above.
const DATA: &str = "https://raw.githubusercontent.com/prashantkhandelwal/XBoxAchievements/8013c0c004ec3d246b2502143339baf6dc60d0ba/Data";

fn words(t: &str) -> Vec<String> {
    let t: String = t.to_lowercase().chars().filter(|c| !"'’.".contains(*c)).map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    t.split_whitespace().map(String::from).collect()
}
/// The site writes "fable-2" for one game and "gears-of-war-iv" for another.
fn number(w: &str) -> &str {
    match w { "ii" => "2", "iii" => "3", "iv" => "4", "v" => "5", "vi" => "6", "vii" => "7", "viii" => "8", "ix" => "9", "xiii" => "13", _ => w }
}
/// Readable title of a list entry; the exact one comes with the import.
pub fn title(game: &str) -> String {
    let slug = game.split_once('/').map_or(game, |g| g.1);
    slug.split('-').filter(|w| !w.is_empty()).map(|w| {
        if w.starts_with('(') || (number(w) != w) { return w.to_uppercase(); }
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}
pub fn console(game: &str) -> &'static str { if game.starts_with("360/") { "Xbox 360" } else { "Xbox One" } }
/// Games whose title has every typed word, closest titles first.
pub fn search(term: &str) -> Vec<&'static str> {
    let q = words(term);
    if q.is_empty() { return vec![]; }
    let mut found: Vec<_> = GAMES.lines().filter_map(|g| {
        let w = words(g.split_once('/')?.1);
        let hit = |a: &String, b: &String| b.starts_with(a.as_str()) || number(a) == number(b);
        q.iter().all(|a| w.iter().any(|b| hit(a, b))).then(|| ((!q.iter().zip(&w).all(|(a, b)| hit(a, b)), w.len(), w), g))
    }).collect();
    found.sort();
    found.into_iter().map(|f| f.1).collect()
}
fn picture(v: &Value) -> Option<Vec<u8>> {
    let bytes = STANDARD.decode(v.as_str()?).ok()?;
    image::load_from_memory(&bytes).is_ok().then_some(bytes)
}
fn read(v: &Value) -> Found {
    let all: Vec<Value> = v["Achievements"].as_array().into_iter().flatten().filter_map(|a| {
        let name = link::decode(a["Name"].as_str()?);
        let icon = picture(&a["Image"]).and_then(|b| {
            let key = format!("local:{:x}.jpg", md5::compute(&b));
            fs::write(icon_file(&key), b).ok().map(|_| key)
        }).unwrap_or_default();
        (!name.is_empty()).then(|| json!({"name": name, "desc": link::decode(&s(&a["Description"])), "icon": icon}))
    }).collect();
    let total = v["TotalAchievements"].as_u64().unwrap_or(0) as usize;
    let note = if total > all.len() { format!("This source lists {} of {total}; the rest are usually DLC or later updates.", all.len()) } else { String::new() };
    Found { name: link::decode(&s(&v["Name"])), all, note, cover: picture(&v["GameInfo"]["BoxImage"]) }
}
/// Blocking: call it from a thread.
pub fn load(game: &str) -> Result<Found, String> {
    let slug: String = game.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    let page = link::get(&format!("{DATA}/XBox{slug}.json"), "The Xbox list")?;
    let v: Value = page.into_json().map_err(|_| "The Xbox list could not be read. Try again.")?;
    link::finish(read(&v))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_games_the_way_people_type_them() {
        for (typed, first) in [("crackdown", "360/crackdown"), ("Fable II", "360/fable-2"), ("fable 2", "360/fable-2"), ("Assassin's Creed 2", "360/assassins-creed-ii"),
            ("gears of war", "360/gears-of-war"), ("L.A. Noire", "360/la-noire"), ("kameo", "360/kameo-elements-of-power"), ("halo 5", "One/halo-5-guardians")] {
            assert_eq!(search(typed).first(), Some(&first), "{typed}: {:?}", &search(typed).iter().take(4).collect::<Vec<_>>());
        }
        assert!(search("  ").is_empty() && search("zzzz").is_empty());
        assert_eq!((title("360/bioshock-(german)"), title("360/assassins-creed-ii")), ("Bioshock (GERMAN)".into(), "Assassins Creed II".into()));
    }
    #[test]
    fn says_when_the_list_is_incomplete() {
        let one = json!({"Name": "G", "TotalAchievements": 3, "GameInfo": {}, "Achievements": [{"Name": " A ", "Description": "do &amp; it", "Image": "not a picture"}]});
        let f = read(&one);
        assert_eq!(f.all, [json!({"name": "A", "desc": "do & it", "icon": ""})]);
        assert!(f.note.contains("1 of 3") && f.cover.is_none());
        assert!(link::finish(read(&json!({"Name": "G"}))).is_err());
    }
    /// Uses the real source: cargo test live -- --ignored
    #[test]
    #[ignore]
    fn live_xbox() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir().join("icons")).unwrap();
        for (game, name, n) in [("360/crackdown", "Crackdown", 43), ("One/halo-5-guardians", "Halo 5: Guardians", 65), ("One/n++", "N++", 0), ("One/halo-the-master-chief-collection-(cn)", "Halo: The Master Chief Collection (CN)", 85)] {
            let f = load(game).unwrap();
            assert_eq!(f.name, name);
            assert!(f.all.len() >= n && f.cover.is_some(), "{game}: {}", f.all.len());
            assert!(f.all.iter().all(|a| icon_file(&s(&a["icon"])).exists()), "{game}");
            println!("{name}: {} · {} · {}", f.all.len(), f.note, f.all[0]);
        }
    }
}
