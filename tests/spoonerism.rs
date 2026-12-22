use std::io::Write;
use sananmuunnos::SpoonMaps;

fn maps_from(words: &[&str], name: &str) -> SpoonMaps {
    let path = std::env::temp_dir().join(format!("sananmuunnos-test-{}-{}.txt", std::process::id(), name));
    let mut f = std::fs::File::create(&path).unwrap();
    for w in words {
        writeln!(f, "{}", w).unwrap();
    }
    drop(f);
    let maps = SpoonMaps::from_text(path.to_str().unwrap());
    std::fs::remove_file(path).ok();
    maps
}

#[test]
fn swaps_initial_syllables() {
    let maps = maps_from(&["kala", "pato", "kato", "pala"], "swap");
    let results = maps.spoonerism("kato");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].rootword, "pato");
    assert_eq!(results[0].endings, vec!["kala"]);
}

#[test]
fn is_case_insensitive() {
    let maps = maps_from(&["kala", "pato", "kato", "pala"], "case");
    assert_eq!(maps.spoonerism("KATO").len(), 1);
}

#[test]
fn unknown_word_gives_no_results() {
    let maps = maps_from(&["kala", "pato", "kato", "pala"], "unknown");
    assert!(maps.spoonerism("xyzzy").is_empty());
}

#[test]
fn check_requires_known_parts() {
    let maps = maps_from(&["kala", "pato", "kato", "pala"], "check");
    assert!(maps.check("kato", "pala"));
    assert!(!maps.check("kato", "xyzzy"));
}

#[test]
fn loads_kotus_xml() {
    let path = std::env::temp_dir().join(format!("sananmuunnos-test-{}.xml", std::process::id()));
    std::fs::write(
        &path,
        "<kotus-sanalista><st><s>kala</s></st><st><s>pato</s></st><st><s>kato</s></st><st><s>pala</s></st></kotus-sanalista>",
    )
    .unwrap();
    let maps = SpoonMaps::from_kotus_xml(path.to_str().unwrap());
    std::fs::remove_file(path).ok();
    assert_eq!(maps.spoonerism("kato")[0].endings, vec!["kala"]);
}

#[test]
fn handles_scandinavian_letters() {
    let maps = maps_from(&["kälä", "pöty", "käty", "pölä"], "umlaut");
    // must not panic on multibyte graphemes
    let _ = maps.spoonerism("käty");
    assert!(maps.check("käty", "pölä"));
}
