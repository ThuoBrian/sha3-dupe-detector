use rand::Rng;
use rand::prelude::SliceRandom;
use sha3::Digest;
use sha3::Sha3_256;
use std::collections::HashMap;

static QUOTES: [&str; 10] = [
    "A part of all you earn is yours to keep.",
    "Wealth, like a tree, grows from a tiny seed.",
    "Pay yourself first.",
    "Live upon less than you earn.",
    "Seek advice from those who are competent through their own experience.",
    "Gold laboreth diligently and contentedly for the wise owner who finds for it profitable employment.",
    "Opportunity is a haughty goddess who wastes no time with those who are unprepared.",
    "Men of action are favored by the goddess of good luck.",
    "Better a little caution than a great regret.",
    "Where determination is, the way can be found.",
];

pub fn generate_random_phrases() -> Vec<&'static str> {
    let mut rng = rand::rng();
    let mut phrases = Vec::new();

    for &phrase in QUOTES.iter() {
        let copies = rng.random_range(1..=3);

        for _ in 0..copies {
            phrases.push(phrase);
        }
    }

    phrases.shuffle(&mut rng);
    phrases
}

pub fn analyze_duplicates(phrases: &[&str]) {
    let mut phrase_hashes: HashMap<_, (usize, &str)> = HashMap::new();
    println!("\n Total Number Of Phrases: {}", phrases.len());

    for phrase in phrases {
        let hash = Sha3_256::digest(phrase.as_bytes());
        let entry = phrase_hashes.entry(hash).or_insert((0, phrase));
        (entry.0) += 1;
    }

    let total_unique_phrases = phrase_hashes.len();
    let mut num_duplicate_phrases = 0;
    let mut num_total_duplicates = 0;

    for (hash, (count, phrase)) in &phrase_hashes {
        if *count > 1 {
            num_duplicate_phrases += 1;
            num_total_duplicates += count - 1;
            println!("{}  - {} times: {}", hex::encode(hash), count, phrase);
        }
    }

    println!("\nTotal Unique Phrases: {}", total_unique_phrases);
    println!("Duplicate Phrases: {}", num_duplicate_phrases);
    println!("Total Duplicates: {}", num_total_duplicates);
}
