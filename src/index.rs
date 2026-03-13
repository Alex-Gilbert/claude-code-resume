// src/index.rs
use crate::types::{Conversation, Message, MessageRef};

pub struct SearchIndex {
    conversations: Vec<Conversation>,
}

impl SearchIndex {
    pub fn new(conversations: Vec<Conversation>) -> Self {
        Self { conversations }
    }

    /// Return all message refs (no filtering), for display when query is empty.
    pub fn all_refs(&self) -> Vec<MessageRef> {
        let mut refs = Vec::new();
        for (ci, conv) in self.conversations.iter().enumerate() {
            for (mi, _) in conv.messages.iter().enumerate() {
                refs.push(MessageRef {
                    conversation_idx: ci,
                    message_idx: mi,
                });
            }
        }
        refs
    }

    /// Fuzzy search across all message texts. Returns matching MessageRefs
    /// sorted by match score (best first), with match indices for highlighting.
    pub fn search(&self, query: &str) -> Vec<(MessageRef, Vec<u32>)> {
        if query.is_empty() {
            return self.all_refs().into_iter().map(|r| (r, vec![])).collect();
        }

        use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
        use nucleo_matcher::{Config, Matcher, Utf32Str};

        let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
        let mut buf = Vec::new();
        let mut matcher = Matcher::new(Config::DEFAULT);
        let mut results: Vec<(MessageRef, u32, Vec<u32>)> = Vec::new();

        for (ci, conv) in self.conversations.iter().enumerate() {
            for (mi, msg) in conv.messages.iter().enumerate() {
                let msg_ref = MessageRef {
                    conversation_idx: ci,
                    message_idx: mi,
                };

                // Search user message.
                let mut text_indices = Vec::new();
                let text_haystack = Utf32Str::new(&msg.text, &mut buf);
                let text_score = pattern.indices(text_haystack, &mut matcher, &mut text_indices);

                // Search Claude's reply.
                let reply_haystack = Utf32Str::new(&msg.reply, &mut buf);
                let reply_score = pattern.score(reply_haystack, &mut matcher);

                match (text_score, reply_score) {
                    (Some(ts), Some(rs)) => {
                        results.push((msg_ref, ts.max(rs), text_indices));
                    }
                    (Some(ts), None) => {
                        results.push((msg_ref, ts, text_indices));
                    }
                    (None, Some(rs)) => {
                        // Reply matched but user text didn't — no text indices to highlight.
                        results.push((msg_ref, rs, vec![]));
                    }
                    (None, None) => {}
                }
            }
        }

        results.sort_by(|a, b| b.1.cmp(&a.1));
        results.into_iter().map(|(r, _, indices)| (r, indices)).collect()
    }

    pub fn get_conversation(&self, idx: usize) -> &Conversation {
        &self.conversations[idx]
    }

    pub fn get_message(&self, msg_ref: &MessageRef) -> &Message {
        &self.conversations[msg_ref.conversation_idx].messages[msg_ref.message_idx]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_data() -> Vec<Conversation> {
        vec![
            Conversation {
                session_id: "s1".into(),
                cwd: "/dev/reepi".into(),
                project_name: "reepi".into(),
                timestamp: 200,
                messages: vec![
                    Message { index: 0, text: "fix the auth login flow".into(), reply: "Looking at auth...".into() },
                    Message { index: 1, text: "the token refresh is broken".into(), reply: "Checking refresh...".into() },
                ],
            },
            Conversation {
                session_id: "s2".into(),
                cwd: "/dev/caspian".into(),
                project_name: "caspian".into(),
                timestamp: 100,
                messages: vec![
                    Message { index: 0, text: "implement the dashboard".into(), reply: "Building dashboard...".into() },
                    Message { index: 1, text: "add auth login page".into(), reply: "Adding login page...".into() },
                ],
            },
        ]
    }

    #[test]
    fn test_all_refs_returns_all_messages() {
        let index = SearchIndex::new(make_test_data());
        let refs = index.all_refs();
        assert_eq!(refs.len(), 4);
    }

    #[test]
    fn test_search_empty_query_returns_all() {
        let index = SearchIndex::new(make_test_data());
        let results = index.search("");
        assert_eq!(results.len(), 4);
    }

    #[test]
    fn test_search_finds_matches() {
        let index = SearchIndex::new(make_test_data());
        let results = index.search("auth login");
        assert!(results.len() >= 2); // "fix the auth login flow" and "add auth login page"
        // First result should have match indices
        assert!(!results[0].1.is_empty());
    }

    #[test]
    fn test_search_no_matches() {
        let index = SearchIndex::new(make_test_data());
        let results = index.search("zzzznonexistent");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_get_message_from_ref() {
        let index = SearchIndex::new(make_test_data());
        let msg_ref = MessageRef { conversation_idx: 0, message_idx: 1 };
        let msg = index.get_message(&msg_ref);
        assert_eq!(msg.text, "the token refresh is broken");
    }

    #[test]
    fn test_search_matches_reply_text() {
        let index = SearchIndex::new(make_test_data());
        // "Building dashboard" only appears in a reply, not in user text
        let results = index.search("Building dashboard");
        assert!(!results.is_empty());
        let msg = index.get_message(&results[0].0);
        assert_eq!(msg.text, "implement the dashboard");
    }

    #[test]
    fn test_search_reply_match_has_no_text_indices() {
        let index = SearchIndex::new(make_test_data());
        // "Checking refresh" only appears in a reply
        let results = index.search("Checking refresh");
        assert!(!results.is_empty());
        // Match came from reply, so text indices should be empty
        assert!(results[0].1.is_empty());
    }
}
