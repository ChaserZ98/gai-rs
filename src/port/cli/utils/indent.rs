pub trait Indentable {
    fn indent(&self, prefix: &str, initial_indent: &str) -> String;
}

impl<T> Indentable for T
where
    T: AsRef<str>,
{
    fn indent(&self, prefix: &str, initial_indent: &str) -> String {
        let mut result = Vec::new();
        let lines = self.as_ref().lines();
        let mut first = true;
        for line in lines {
            let mut new_line = String::new();
            if first {
                new_line.push_str(initial_indent);
                first = false;
            } else {
                new_line.push_str(prefix);
            }
            new_line.push_str(line);
            result.push(new_line);
        }
        result.join("\n")
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn test_indent_string() {
        let prefix = "  ";
        let initial_indent = "  *";
        let text = "Hello\nWorld";
        let target_text = "  *Hello\n  World";
        assert_eq!(text.indent(prefix, initial_indent), target_text);
    }

    #[test]
    fn test_indent_vec_string() {
        let prefix = "  ";
        let initial_indent = "  *";
        let text = ["Hello\nWorld1", "Hello\nWorld2"];
        let target_text = "  *Hello\n  World1\n  *Hello\n  World2";
        let result = text
            .iter()
            .map(|s| s.indent(prefix, initial_indent))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(result, target_text);
    }
}
