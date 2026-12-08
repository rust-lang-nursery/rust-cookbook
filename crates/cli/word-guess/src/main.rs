// ANCHOR: game
use std::collections::HashSet;
use std::env;
use std::io::{self, BufRead, Write};

fn play(word: &str, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let word = word.to_ascii_lowercase();
    let mut guessed = HashSet::new();
    let mut misses = 0;
    let mut lines = input.lines();
    loop {
        let visible: String = word
            .chars()
            .map(|c| if guessed.contains(&c) { c } else { '_' })
            .collect();
        writeln!(output, "{visible} ({misses}/6 misses)")?;
        if visible == word {
            return writeln!(output, "You win!");
        }
        if misses == 6 {
            return writeln!(output, "Out of guesses! The word was {word}.");
        }
        write!(output, "Guess a letter: ")?;
        output.flush()?;
        let Some(line) = lines.next().transpose()? else {
            return Ok(());
        };
        let bytes = line.as_bytes();
        if bytes.len() != 1 || !bytes[0].is_ascii_alphabetic() {
            writeln!(output, "Enter one ASCII letter.")?;
            continue;
        }
        let letter = char::from(bytes[0].to_ascii_lowercase());
        if !guessed.insert(letter) {
            writeln!(output, "Already guessed.")?;
        } else if !word.contains(letter) {
            misses += 1;
        }
    }
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let secret = args.next();
    let word = secret.as_deref().and_then(|s| s.to_str()).filter(|s| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic()) && args.next().is_none()
    });
    let word = word.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Supply one word of ASCII letters.",
        )
    })?;
    play(word, io::stdin().lock(), io::stdout().lock())
}
// ANCHOR_END: game

#[cfg(test)]
mod tests {
    use super::*;

    fn session(guesses: &str) -> String {
        let mut output = Vec::new();
        play("Pep", guesses.as_bytes(), &mut output).unwrap();
        String::from_utf8(output).unwrap()
    }

    #[test]
    fn reveals_all_occurrences_and_wins() {
        let output = session("P\ne\n");
        assert!(output.contains("p_p (0/6 misses)"));
        assert!(output.ends_with("pep (0/6 misses)\nYou win!\n"));
    }

    #[test]
    fn loses_on_sixth_distinct_miss() {
        let output = session("a\nA\nb\nc\nd\nf\ng\n");
        assert!(output.contains("Already guessed.\n___ (1/6 misses)"));
        assert!(output.ends_with("___ (6/6 misses)\nOut of guesses! The word was pep.\n"));
    }
}
