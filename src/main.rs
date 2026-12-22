use clap::Parser;
use sananmuunnos::SpoonMaps;

fn load_maps(filename: &str, ftype: &str) -> SpoonMaps {
    match ftype {
        "kotusxml" => SpoonMaps::from_kotus_xml(filename),
        "text" => SpoonMaps::from_text(filename),
        _ => panic!("Unknown match type")
    }
}

#[derive(Parser)]
#[command(name = "sananmuunnos", version, author)]
struct Args {
    /// word list
    #[arg(short, long, value_name = "FILE", default_value = "sanat.xml")]
    wordlist: String,

    /// format
    #[arg(short, long, value_name = "FORMAT", default_value = "kotusxml")]
    format: String,

    /// Dirty word
    #[arg(value_name = "WORD")]
    word: Option<String>,
}

fn main() {
    let args = Args::parse();

    if let Some(word) = args.word {
        let spoonmaps = load_maps(&args.wordlist, &args.format);
        for wordresult in spoonmaps.spoonerism(&word).iter() {
            println!("{}", wordresult.rootword);
            for ending in wordresult.endings.iter() {
                println!("      {}", ending);
            }
        }
    }
}
