//! Clarification Phase Handler
//!
//! Implements the Clarification phase of the workflow where automation asks clarifying questions
//! and collects developer answers to refine the analysis. This is the third phase in the 7-phase workflow.
//!
//! Implements Requirements:
//! - Requirement 20: Multi-Step AI-Automation Collaboration
//! - Requirement 23: No Invention Without Metadata
//! - Requirement 24: Explicit Developer Approval for Architecture
//! - Requirement 68: AI Responsibilities
//! - Requirement 70: Research-First Implementation

use crate::workflow::{
    PhaseContext, PhaseHandler, PhaseOutput, WorkflowPhase, WorkflowResult, WorkflowError,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Clarification question for the developer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationQuestion {
    /// Unique identifier for this question
    pub question_id: String,

    /// The question text
    pub question: String,

    /// Question type (free_text, multiple_choice, yes_no, structured)
    pub question_type: QuestionType,

    /// Possible answers for multiple choice questions
    pub options: Option<Vec<String>>,

    /// Whether this question is required
    pub required: bool,

    /// Context or explanation for the question
    pub context: Option<String>,

    /// Priority level (1-5, where 1 is highest)
    pub priority: u8,

    /// Related assumption that this question clarifies
    pub related_assumption: Option<String>,
}

impl ClarificationQuestion {
    /// Create a new clarification question
    pub fn new(question: String, question_type: QuestionType) -> Self {
        ClarificationQuestion {
            question_id: Uuid::new_v4().to_string(),
            question,
            question_type,
            options: None,
            required: true,
            context: None,
            priority: 3,
            related_assumption: None,
        }
    }

    /// Set options for multiple choice questions
    pub fn with_options(mut self, options: Vec<String>) -> Self {
        self.options = Some(options);
        self
    }

    /// Set whether question is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set context for the question
    pub fn with_context(mut self, context: String) -> Self {
        self.context = Some(context);
        self
    }

    /// Set priority level
    pub fn with_priority(mut self, priority: u8) -> Self {
        self.priority = priority.clamp(1, 5);
        self
    }

    /// Set related assumption
    pub fn with_related_assumption(mut self, assumption: String) -> Self {
        self.related_assumption = Some(assumption);
        self
    }
}

/// Question type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    /// Free-form text answer
    FreeText,

    /// Multiple choice from predefined options
    MultipleChoice,

    /// Yes/No question
    YesNo,

    /// Structured data (JSON)
    Structured,

    /// Numeric answer
    Numeric,
}

impl std::fmt::Display for QuestionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuestionType::FreeText => write!(f, "FreeText"),
            QuestionType::MultipleChoice => write!(f, "MultipleChoice"),
            QuestionType::YesNo => write!(f, "YesNo"),
            QuestionType::Structured => write!(f, "Structured"),
            QuestionType::Numeric => write!(f, "Numeric"),
        }
    }
}

/// Developer's answer to a clarification question
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationAnswer {
    /// ID of the question being answered
    pub question_id: String,

    /// The answer value
    pub answer: String,

    /// Whether answer was validated successfully
    pub validated: bool,

    /// Validation error message if validation failed
    pub validation_error: Option<String>,
}

impl ClarificationAnswer {
    /// Create a new clarification answer
    pub fn new(question_id: String, answer: String) -> Self {
        ClarificationAnswer {
            question_id,
            answer,
            validated: false,
            validation_error: None,
        }
    }

    /// Mark as validated
    pub fn validated(mut self) -> Self {
        self.validated = true;
        self.validation_error = None;
        self
    }

    /// Mark as validation failed
    pub fn with_validation_error(mut self, error: String) -> Self {
        self.validated = false;
        self.validation_error = Some(error);
        self
    }
}

/// Clarification round result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationRound {
    /// Unique identifier for this clarification round
    pub round_id: String,

    /// Questions asked in this round
    pub questions: Vec<ClarificationQuestion>,

    /// Answers provided by developer
    pub answers: Vec<ClarificationAnswer>,

    /// Whether all required answers were provided
    pub complete: bool,

    /// Whether additional clarification is needed
    pub needs_additional_clarification: bool,
}

impl ClarificationRound {
    /// Create a new clarification round
    pub fn new() -> Self {
        ClarificationRound {
            round_id: Uuid::new_v4().to_string(),
            questions: Vec::new(),
            answers: Vec::new(),
            complete: false,
            needs_additional_clarification: false,
        }
    }

    /// Add a question
    pub fn add_question(mut self, question: ClarificationQuestion) -> Self {
        self.questions.push(question);
        self
    }

    /// Add an answer
    pub fn add_answer(mut self, answer: ClarificationAnswer) -> Self {
        self.answers.push(answer);
        self
    }

    /// Check if all required questions have been answered
    pub fn all_required_answered(&self) -> bool {
        let required_questions: Vec<_> = self
            .questions
            .iter()
            .filter(|q| q.required)
            .collect();

        required_questions.iter().all(|q| {
            self.answers
                .iter()
                .any(|a| a.question_id == q.question_id && a.validated)
        })
    }

    /// Get unanswered required questions
    pub fn unanswered_required_questions(&self) -> Vec<&ClarificationQuestion> {
        self.questions
            .iter()
            .filter(|q| {
                q.required
                    && !self
                        .answers
                        .iter()
                        .any(|a| a.question_id == q.question_id && a.validated)
            })
            .collect()
    }
}

impl Default for ClarificationRound {
    fn default() -> Self {
        Self::new()
    }
}

/// Question generator for creating clarification questions
pub struct QuestionGenerator;

impl QuestionGenerator {
    /// Generate clarification questions from assumptions
    pub fn generate_from_assumptions(
        assumptions: &[serde_json::Value],
    ) -> Vec<ClarificationQuestion> {
        let mut questions = Vec::new();

        for assumption in assumptions {
            if let Some(obj) = assumption.as_object() {
                if let Some(description) = obj.get("description").and_then(|v| v.as_str()) {
                    if let Some(risk_level) = obj.get("risk_level").and_then(|v| v.as_str()) {
                        // High-risk assumptions get higher priority
                        let question_priority = match risk_level {
                            "high" => 1,
                            "medium" => 2,
                            "low" => 3,
                            _ => 3,
                        };

                        let question = match description {
                            desc if desc.contains("database") => {
                                ClarificationQuestion::new(
                                    "What database system would you like to use?".to_string(),
                                    QuestionType::MultipleChoice,
                                )
                                .with_options(vec![
                                    "PostgreSQL".to_string(),
                                    "MySQL".to_string(),
                                    "MongoDB".to_string(),
                                    "DynamoDB".to_string(),
                                    "Other".to_string(),
                                ])
                                .with_context("Database choice affects schema generation and ORM selection".to_string())
                                .with_priority(question_priority)
                                .with_related_assumption(description.to_string())
                            }
                            desc if desc.contains("authentication") => {
                                ClarificationQuestion::new(
                                    "What authentication mechanism do you need?".to_string(),
                                    QuestionType::MultipleChoice,
                                )
                                .with_options(vec![
                                    "JWT".to_string(),
                                    "OAuth2".to_string(),
                                    "Session-based".to_string(),
                                    "API Key".to_string(),
                                    "Other".to_string(),
                                ])
                                .with_context("Authentication choice affects security implementation".to_string())
                                .with_priority(question_priority)
                                .with_related_assumption(description.to_string())
                            }
                            desc if desc.contains("error") || desc.contains("validation") => {
                                ClarificationQuestion::new(
                                    "What error handling strategy do you prefer?".to_string(),
                                    QuestionType::MultipleChoice,
                                )
                                .with_options(vec![
                                    "Exceptions".to_string(),
                                    "Result types".to_string(),
                                    "Error codes".to_string(),
                                    "Custom error objects".to_string(),
                                ])
                                .with_context("Error handling affects code structure and API design".to_string())
                                .with_priority(question_priority)
                                .with_related_assumption(description.to_string())
                            }
                            _ => {
                                ClarificationQuestion::new(
                                    format!("Please clarify: {}", description),
                                    QuestionType::FreeText,
                                )
                                .with_priority(question_priority)
                                .with_related_assumption(description.to_string())
                            }
                        };

                        questions.push(question);
                    }
                }
            }
        }

        // Sort by priority
        questions.sort_by_key(|q| q.priority);

        // Limit to 5-7 questions per round
        questions.truncate(7);

        questions
    }

    /// Generate questions for missing architectural decisions
    pub fn generate_architecture_questions() -> Vec<ClarificationQuestion> {
        vec![
            ClarificationQuestion::new(
                "What is your preferred architecture pattern?".to_string(),
                QuestionType::MultipleChoice,
            )
            .with_options(vec![
                "Monolithic".to_string(),
                "Microservices".to_string(),
                "Serverless".to_string(),
                "Layered".to_string(),
                "Event-driven".to_string(),
            ])
            .with_context("Architecture pattern affects code organization and deployment strategy".to_string())
            .with_priority(1),
            ClarificationQuestion::new(
                "What is your target deployment environment?".to_string(),
                QuestionType::MultipleChoice,
            )
            .with_options(vec![
                "Docker/Kubernetes".to_string(),
                "AWS Lambda".to_string(),
                "Traditional VPS".to_string(),
                "On-premise".to_string(),
                "Other".to_string(),
            ])
            .with_context("Deployment target affects infrastructure code generation".to_string())
            .with_priority(2),
        ]
    }

    /// Generate questions for missing entity details
    pub fn generate_entity_questions(entity_name: &str) -> Vec<ClarificationQuestion> {
        vec![
            ClarificationQuestion::new(
                format!("What are the key attributes of the {} entity?", entity_name),
                QuestionType::FreeText,
            )
            .with_context("List the main properties/fields for this entity".to_string())
            .with_priority(1),
            ClarificationQuestion::new(
                format!("Does {} have any relationships with other entities?", entity_name),
                QuestionType::YesNo,
            )
            .with_context("Relationships affect database schema and API design".to_string())
            .with_priority(2),
        ]
    }
}

/// Answer validator for validating developer responses
pub struct AnswerValidator;

impl AnswerValidator {
    /// Validate an answer
    pub fn validate(
        answer: &ClarificationAnswer,
        question: &ClarificationQuestion,
    ) -> ClarificationAnswer {
        let mut validated_answer = answer.clone();

        match question.question_type {
            QuestionType::FreeText => {
                // Validate non-empty
                if answer.answer.trim().is_empty() {
                    validated_answer =
                        validated_answer.with_validation_error("Answer cannot be empty".to_string());
                } else {
                    validated_answer = validated_answer.validated();
                }
            }
            QuestionType::MultipleChoice => {
                // Validate against options
                if let Some(options) = &question.options {
                    if options.contains(&answer.answer) {
                        validated_answer = validated_answer.validated();
                    } else {
                        validated_answer = validated_answer.with_validation_error(
                            format!("Answer must be one of: {}", options.join(", ")),
                        );
                    }
                }
            }
            QuestionType::YesNo => {
                // Validate yes/no
                let lower = answer.answer.to_lowercase();
                if lower == "yes" || lower == "no" || lower == "y" || lower == "n" {
                    validated_answer = validated_answer.validated();
                } else {
                    validated_answer = validated_answer
                        .with_validation_error("Answer must be 'yes' or 'no'".to_string());
                }
            }
            QuestionType::Numeric => {
                // Validate numeric
                if answer.answer.parse::<f64>().is_ok() {
                    validated_answer = validated_answer.validated();
                } else {
                    validated_answer =
                        validated_answer.with_validation_error("Answer must be a number".to_string());
                }
            }
            QuestionType::Structured => {
                // Validate JSON
                if serde_json::from_str::<Value>(&answer.answer).is_ok() {
                    validated_answer = validated_answer.validated();
                } else {
                    validated_answer =
                        validated_answer.with_validation_error("Answer must be valid JSON".to_string());
                }
            }
        }

        validated_answer
    }
}

/// Clarification Phase Handler
pub struct ClarificationPhaseHandler {
    /// Current clarification round
    current_round: Option<ClarificationRound>,

    /// Maximum number of clarification rounds
    max_rounds: usize,

    /// Current round number
    round_number: usize,
}

impl ClarificationPhaseHandler {
    /// Create a new clarification phase handler
    pub fn new() -> Self {
        ClarificationPhaseHandler {
            current_round: None,
            max_rounds: 3,
            round_number: 0,
        }
    }

    /// Set maximum number of rounds
    pub fn with_max_rounds(mut self, max_rounds: usize) -> Self {
        self.max_rounds = max_rounds;
        self
    }

    /// Generate clarification questions from analysis results
    fn generate_questions(
        &self,
        analysis_output: &PhaseOutput,
    ) -> WorkflowResult<Vec<ClarificationQuestion>> {
        let mut questions = Vec::new();

        // Get assumptions from analysis output
        if let Some(assumptions_value) = analysis_output.data.get("assumptions") {
            if let Some(assumptions_array) = assumptions_value.as_array() {
                let generated = QuestionGenerator::generate_from_assumptions(assumptions_array);
                questions.extend(generated);
            }
        }

        // Add architecture questions if not already covered
        if questions.len() < 5 {
            let arch_questions = QuestionGenerator::generate_architecture_questions();
            questions.extend(arch_questions);
        }

        Ok(questions)
    }

    /// Create a clarification round
    fn create_round(&self, questions: Vec<ClarificationQuestion>) -> ClarificationRound {
        let mut round = ClarificationRound::new();
        for question in questions {
            round = round.add_question(question);
        }
        round
    }

    /// Process developer answers
    fn process_answers(
        &self,
        round: &mut ClarificationRound,
        answers: Vec<ClarificationAnswer>,
    ) -> WorkflowResult<()> {
        for mut answer in answers {
            // Find the corresponding question
            if let Some(question) = round.questions.iter().find(|q| q.question_id == answer.question_id) {
                // Validate the answer
                answer = AnswerValidator::validate(&answer, question);
                // Add answer to the round's answers vector directly
                round.answers.push(answer);
            }
        }

        // Check if all required questions are answered
        round.complete = round.all_required_answered();

        Ok(())
    }
}

impl Default for ClarificationPhaseHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl PhaseHandler for ClarificationPhaseHandler {
    fn phase(&self) -> WorkflowPhase {
        WorkflowPhase::Clarification
    }

    fn execute(&mut self, context: &PhaseContext) -> WorkflowResult<PhaseOutput> {
        // Get analysis output from previous phase
        let analysis_output = context.previous_output.as_ref().ok_or_else(|| {
            WorkflowError::PhaseExecutionFailed {
                phase: "Clarification".to_string(),
                reason: "No analysis output found from previous phase".to_string(),
            }
        })?;

        // Increment round number
        self.round_number += 1;

        // Generate clarification questions
        let questions = self.generate_questions(analysis_output)?;

        if questions.is_empty() {
            // No clarification needed
            let mut output = PhaseOutput::new(WorkflowPhase::Clarification);
            output = output.with_message("No clarification questions needed".to_string());
            output = output.with_data(
                "clarification_needed".to_string(),
                Value::Bool(false),
            );
            return Ok(output);
        }

        // Create clarification round
        let round = self.create_round(questions.clone());
        self.current_round = Some(round.clone());

        // Create phase output
        let mut output = PhaseOutput::new(WorkflowPhase::Clarification);

        // Add questions to output
        output = output.with_data(
            "round_id".to_string(),
            Value::String(round.round_id.clone()),
        );
        output = output.with_data(
            "round_number".to_string(),
            Value::Number(serde_json::Number::from(self.round_number as u64)),
        );
        output = output.with_data(
            "questions".to_string(),
            serde_json::to_value(&questions).unwrap_or(Value::Null),
        );
        output = output.with_data(
            "clarification_needed".to_string(),
            Value::Bool(true),
        );

        // Add messages
        output = output.with_message(format!(
            "Clarification round {} with {} questions",
            self.round_number,
            questions.len()
        ));

        // Require approval to proceed with answers
        output = output.with_approval_required(
            "Developer answers to clarification questions required".to_string(),
        );

        Ok(output)
    }

    fn description(&self) -> String {
        "Clarification Phase: Ask clarifying questions and collect developer answers".to_string()
    }
}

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
        let answer = ClarificationAnswer::new(
            "q1".to_string(),
            "PostgreSQL".to_string(),
        ).validated();

        assert_eq!(answer.question_id, "q1");
        assert_eq!(answer.answer, "PostgreSQL");
        assert!(answer.validated);
    }

    #[test]
    fn test_clarification_round() {
        let mut round = ClarificationRound::new();
        let question = ClarificationQuestion::new(
            "Test?".to_string(),
            QuestionType::YesNo,
        );
        let question_id = question.question_id.clone();

        round = round.add_question(question);
        assert_eq!(round.questions.len(), 1);

        let answer = ClarificationAnswer::new(question_id, "yes".to_string()).validated();
        round = round.add_answer(answer);
        assert_eq!(round.answers.len(), 1);
    }

    #[test]
    fn test_question_generator() {
        let assumptions = vec![
            serde_json::json!({
                "description": "No explicit database specified",
                "risk_level": "high",
                "needs_clarification": true
            }),
        ];

        let questions = QuestionGenerator::generate_from_assumptions(&assumptions);
        assert!(!questions.is_empty());
    }

    #[test]
    fn test_answer_validator_free_text() {
        let question = ClarificationQuestion::new(
            "What is your name?".to_string(),
            QuestionType::FreeText,
        );

        let valid_answer = ClarificationAnswer::new("q1".to_string(), "John".to_string());
        let validated = AnswerValidator::validate(&valid_answer, &question);
        assert!(validated.validated);

        let invalid_answer = ClarificationAnswer::new("q1".to_string(), "".to_string());
        let validated = AnswerValidator::validate(&invalid_answer, &question);
        assert!(!validated.validated);
    }

    #[test]
    fn test_answer_validator_multiple_choice() {
        let question = ClarificationQuestion::new(
            "Choose one".to_string(),
            QuestionType::MultipleChoice,
        )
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
        let question = ClarificationQuestion::new(
            "Yes or no?".to_string(),
            QuestionType::YesNo,
        );

        let valid_answer = ClarificationAnswer::new("q1".to_string(), "yes".to_string());
        let validated = AnswerValidator::validate(&valid_answer, &question);
        assert!(validated.validated);

        let invalid_answer = ClarificationAnswer::new("q1".to_string(), "maybe".to_string());
        let validated = AnswerValidator::validate(&invalid_answer, &question);
        assert!(!validated.validated);
    }

    #[test]
    fn test_answer_validator_numeric() {
        let question = ClarificationQuestion::new(
            "How many?".to_string(),
            QuestionType::Numeric,
        );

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
