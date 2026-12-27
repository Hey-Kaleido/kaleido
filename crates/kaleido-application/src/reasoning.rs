//! Thinks before acting: the model of this computer reasons, and the evidence in the sentence decides.
use crate::LocalModel;
use jiff::ZonedDateTime;
use kaleido_domain::{Step, Verdict, reason};

/// Works out what a sentence asks for, one request after another. None when the model could not answer.
pub async fn think(model: &impl LocalModel, sentence: &str, now: &ZonedDateTime) -> Option<Verdict> {
    let (mut steps, mut is_doubtful) = (Vec::new(), false);
    for words in reason::requests(sentence, now) {
        let answers = model.fill(&reason::choice_form(&words)).await?;
        let choice = reason::deliberate(&words, &answers, now)?;
        // A part that needs an answer takes the whole sentence with it: whoever answers must read all of it.
        if choice.is_answer() {
            return Some(Verdict::Answer);
        }
        let values = match choice.values_form(&words) {
            // What the sentence says by itself may be enough.
            Some(form) => model.fill(&form).await.unwrap_or_default(),
            None => Vec::new(),
        };
        let Some(command) = choice.command(&words, &values, now) else { return Some(Verdict::Answer) };
        is_doubtful |= choice.is_doubtful(&words, &command);
        steps.push(Step { command, words });
    }
    Some(reason::verdict(steps, is_doubtful))
}
