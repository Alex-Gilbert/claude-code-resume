// src/types.rs

/// A single user message within a conversation, with its assistant reply.
#[derive(Debug, Clone)]
pub struct Message {
    /// Position of this message within the conversation (0-indexed)
    pub index: usize,
    /// The user's message text
    pub text: String,
    /// The assistant's reply text (text blocks only, concatenated)
    pub reply: String,
}

/// A parsed Claude Code conversation (one JSONL file).
#[derive(Debug, Clone)]
pub struct Conversation {
    /// UUID session identifier (filename sans .jsonl)
    pub session_id: String,
    /// Working directory for this conversation
    pub cwd: String,
    /// Project name (basename of cwd)
    pub project_name: String,
    /// File modification time as unix timestamp
    pub timestamp: u64,
    /// All user messages in this conversation
    pub messages: Vec<Message>,
}

/// A reference to a specific message, used as a search result.
#[derive(Debug, Clone)]
pub struct MessageRef {
    /// Index into the conversations vec
    pub conversation_idx: usize,
    /// Index into the conversation's messages vec
    pub message_idx: usize,
}
