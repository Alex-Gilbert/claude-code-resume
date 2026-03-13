// src/output.rs

/// Format a shell command to cd into the conversation's directory and resume the session.
/// Uses single-quoting for shell safety.
pub fn format_resume_command(cwd: &str, session_id: &str) -> String {
    format!(
        "cd '{}' && claude --resume '{}'",
        shell_escape(cwd),
        shell_escape(session_id)
    )
}

/// Escape a string for use inside single quotes.
/// The only character that needs escaping in single quotes is the single quote itself.
fn shell_escape(s: &str) -> String {
    s.replace('\'', "'\\''")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_path() {
        let cmd = format_resume_command("/Users/alex/dev/reepi", "abc-123");
        assert_eq!(cmd, "cd '/Users/alex/dev/reepi' && claude --resume 'abc-123'");
    }

    #[test]
    fn test_path_with_spaces() {
        let cmd = format_resume_command("/Users/alex/my project", "def-456");
        assert_eq!(cmd, "cd '/Users/alex/my project' && claude --resume 'def-456'");
    }

    #[test]
    fn test_path_with_single_quotes() {
        let cmd = format_resume_command("/Users/alex/it's a dir", "ghi-789");
        assert_eq!(cmd, "cd '/Users/alex/it'\\''s a dir' && claude --resume 'ghi-789'");
    }
}
