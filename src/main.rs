use entropy_rng::{
    EntropyDraw, EntropyRNG,
    helpers::{compute_probabilities, find_lambda},
};

// Example usage
fn main() {
    // range based on this link: https://www.unicode.org/glossary/#unicode_scalar_value
    let all_chars: Vec<char> = ('a'..='z').chain('A'..='Z').chain('0'..='9').collect();
    println!("all_chars: {}", all_chars.iter().collect::<String>());

    let drawer = EntropyDraw::new(2.0, all_chars.clone());
    let samples: Vec<char> = (0..100).map(|_| *drawer.draw()).collect();
    let gen_string: String = samples.iter().collect();

    let rng = EntropyRNG::new(62, 2.0);
    let samples: Vec<usize> = (0..100).map(|_| rng.draw()).collect();
    //println!("{:?}", samples);
    //println!("{:?}", rng.get_probabilities());

    let lambda = find_lambda(62, 2.0, 1e-6, 1000);
    let probs = compute_probabilities(62, lambda);

    println!("{:?}", probs);
}
