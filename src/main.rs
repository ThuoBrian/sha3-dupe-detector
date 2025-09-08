use sha3_dupe_detector::*;

fn main() {
    let phrases = generate_random_phrases();
    analyze_duplicates(&phrases);
}
