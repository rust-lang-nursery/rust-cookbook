// ANCHOR: game
use anyhow::{Context, Result, bail, ensure};
use std::collections::HashSet;
use std::env;
use std::io::{self, BufRead, IsTerminal, Write};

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
        write!(output, "Guess a letter (a-z): ")?;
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

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let (Some(secret), None) = (args.next(), args.next()) else {
        bail!("Supply exactly one secret word.");
    };
    let word = secret
        .to_str()
        .context("Secret word must be valid UTF-8.")?;
    ensure!(
        !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphabetic()),
        "Secret word must be a non-empty word of ASCII letters.",
    );
    let mut stdout = io::stdout().lock();
    if stdout.is_terminal() {
        write!(stdout, "\x1b[2J\x1b[3J\x1b[H")?;
        stdout.flush()?;
    }
    play(word, io::stdin().lock(), stdout)?;
    Ok(())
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

    #[test]
    fn ignores_invalid_guesses_and_stops_on_eof() {
        let output = session("\npe\n1\np\n");
        assert_eq!(output.matches("Enter one ASCII letter.\n").count(), 3);
        assert!(output.ends_with("p_p (0/6 misses)\nGuess a letter (a-z): "));
    }
}
