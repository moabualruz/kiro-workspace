#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clarification_question_creation() {
        let question = ClarificationQuestion::new(
            "What database do you want?".to_string(),
            QuestionType::MultipleChoice,
        )
        .with_options(vec!["PostgreSQL".to_string(), "MySQL".to_string()])
        .with_priority(1);

        assert_eq!(question.question, "What database do you want?");
        assert_eq!(question.question_type, QuestionType::MultipleChoice);
        assert_eq!(question.priority, 1);
        assert!(question.options.is_some());
    }

    #[test]
    fn test_clarification_answer_creation() {
        let answer =
            ClarificationAnswer::new("q1".to_string(), "PostgreSQL".to_string()).validated();

        assert_eq!(answer.question_id, "q1");
        assert_eq!(answer.answer, "PostgreSQL");
        assert!(answer.validated);
    }

    #[test]
    fn test_clarification_round() {
        let mut round = ClarificationRound::new();
        let question = ClarificationQuestion::new("Test?".to_string(), QuestionType::YesNo);
        let question_id = question.question_id.clone();

        round = round.add_question(question);
        assert_eq!(round.questions.len(), 1);

        let answer = ClarificationAnswer::new(question_id, "yes".to_string()).validated();
        round = round.add_answer(answer);
        assert_eq!(round.answers.len(), 1);
    }

    #[test]
    fn test_question_generator() {
        let assumptions = vec![serde_json::json!({
            "description": "No explicit database specified",
            "risk_level": "high",
            "needs_clarification": true
        })];

        let questions = QuestionGenerator::generate_from_assumptions(&assumptions);
        assert!(!questions.is_empty());
    }

    #[test]
    fn test_answer_validator_free_text() {
        let question =
            ClarificationQuestion::new("What is your name?".to_string(), QuestionType::FreeText);

        let valid_answer = ClarificationAnswer::new("q1".to_string(), "John".to_string());
        let validated = AnswerValidator::validate(&valid_answer, &question);
        assert!(validated.validated);

        let invalid_answer = ClarificationAnswer::new("q1".to_string(), "".to_string());
        let validated = AnswerValidator::validate(&invalid_answer, &question);
        assert!(!validated.validated);
    }

    #[test]
    fn test_answer_validator_multiple_choice() {
        let question =
            ClarificationQuestion::new("Choose one".to_string(), QuestionType::MultipleChoice)
                .with_options(vec!["A".to_string(), "B".to_string()]);

        let valid_answer = ClarificationAnswer::new("q1".to_string(), "A".to_string());
        let validated = AnswerValidator::validate(&valid_answer, &question);
        assert!(validated.validated);

        let invalid_answer = ClarificationAnswer::new("q1".to_string(), "C".to_string());
        let validated = AnswerValidator::validate(&invalid_answer, &question);
        assert!(!validated.validated);
    }

    #[test]
    fn test_answer_validator_yes_no() {
        let question = ClarificationQuestion::new("Yes or no?".to_string(), QuestionType::YesNo);

        let valid_answer = ClarificationAnswer::new("q1".to_string(), "yes".to_string());
        let validated = AnswerValidator::validate(&valid_answer, &question);
        assert!(validated.validated);

        let invalid_answer = ClarificationAnswer::new("q1".to_string(), "maybe".to_string());
        let validated = AnswerValidator::validate(&invalid_answer, &question);
        assert!(!validated.validated);
    }

    #[test]
    fn test_answer_validator_numeric() {
        let question = ClarificationQuestion::new("How many?".to_string(), QuestionType::Numeric);

        let valid_answer = ClarificationAnswer::new("q1".to_string(), "42".to_string());
        let validated = AnswerValidator::validate(&valid_answer, &question);
        assert!(validated.validated);

        let invalid_answer = ClarificationAnswer::new("q1".to_string(), "not a number".to_string());
        let validated = AnswerValidator::validate(&invalid_answer, &question);
        assert!(!validated.validated);
    }

    #[test]
    fn test_clarification_phase_handler() {
        let handler = ClarificationPhaseHandler::new().with_max_rounds(2);
        assert_eq!(handler.phase(), WorkflowPhase::Clarification);
        assert_eq!(handler.max_rounds, 2);
    }
}

