/// Splits a request path into `["", "prompts", ...]`.
///
/// Behind API Gateway the runtime reports the path with the stage in front
/// (`/dev/prompts/daily`), so everything before `prompts` is ignored.
pub fn route_parts(path: &str) -> Vec<&str> {
    std::iter::once("")
        .chain(path.split('/').filter(|s| !s.is_empty()).skip_while(|s| *s != "prompts"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::route_parts;

    #[test]
    fn ignores_the_stage_prefix() {
        assert_eq!(route_parts("/dev/prompts/daily"), vec!["", "prompts", "daily"]);
        assert_eq!(route_parts("/prompts/daily"), vec!["", "prompts", "daily"]);
        assert_eq!(route_parts("/dev/prompts"), vec!["", "prompts"]);
        assert_eq!(route_parts("/dev/prompts/category/growth"), vec!["", "prompts", "category", "growth"]);
    }

    #[test]
    fn leaves_unrelated_paths_unmatched() {
        assert_eq!(route_parts("/dev/entries"), vec![""]);
    }
}
