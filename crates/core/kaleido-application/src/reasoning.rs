//! Thinks before acting: the model of this computer chooses the tools, reads what each one needs, and changes nothing itself.
use crate::LocalModel;
use jiff::ZonedDateTime;
use kaleido_domain::{AnswerShape, Step, Verdict, reason};

/// Works out what a request asks for, one thing after another. None when the model could not think.
pub async fn think(model: &impl LocalModel, request: &str, now: &ZonedDateTime) -> Option<Verdict> {
    let plan = model.fill(&reason::plan_form(request)).await?;
    let mut steps = Vec::new();
    for intent in reason::intents(&plan)? {
        let values = match reason::values_form(&intent, request) {
            Some(form) => model.fill(&form).await?.into_iter().next()?,
            None => Vec::new(),
        };
        // Doing half of a request without a word about the rest would mislead.
        let Some(command) = reason::command(intent.tool, &values, request, now) else { return Some(Verdict::Answer { shape: AnswerShape::Words }) };
        steps.push(Step { command, words: request.into() });
    }
    Some(reason::verdict(steps, reason::shape(&plan)))
}
