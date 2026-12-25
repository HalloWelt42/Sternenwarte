//! Liest einen vorhandenen Wissensordner und zeigt, was darin steht: wissen <Ordner>
use sternenwarte_kern::wiki::Wissensordner;
fn main() {
    let w = Wissensordner::neu(std::env::args().nth(1).expect("Ordner fehlt").into());
    let alle = w.alle();
    let kaputt: Vec<_> = alle.iter().filter(|e| w.lesen(&e.schluessel).is_none_or(|a| a.absaetze.is_empty())).collect();
    println!(
        "{} Artikel, {} MB, nicht lesbar: {kaputt:?}",
        alle.len(),
        alle.iter().map(|e| e.bytes).sum::<u64>() / 1_000_000
    );
    if let Some(a) = w.lesen("Etamin") {
        println!("{:?}", a.bilder);
    }
}
