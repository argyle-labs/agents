include!(concat!(env!("OUT_DIR"), "/embedded_agents.rs"));

use crate::def::Contribution;

pub const CORE_SECTION: &str = include_str!("templates/core.md");

pub fn with_core(body: &str) -> String {
    let core = CORE_SECTION.trim();
    if body.contains(core) {
        return body.to_string();
    }
    let lines: Vec<&str> = body.lines().collect();
    if lines.first().map(|l| l.trim()) == Some("---")
        && let Some(end) = lines[1..].iter().position(|l| l.trim() == "---")
    {
        let (head, rest) = lines.split_at(end + 2);
        return format!(
            "{}\n\n{core}\n\n{}\n",
            head.join("\n"),
            rest.join("\n").trim()
        );
    }
    format!("{core}\n\n{}\n", body.trim())
}

pub fn base_roster_agents() -> Vec<Contribution> {
    embedded_agent_names()
        .iter()
        .filter_map(|name| {
            Some(Contribution {
                name: name.to_string(),
                body: with_core(embedded_agent(name)?),
                origin: "embedded".to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_roster_agent_has_frontmatter_description_and_core_once() {
        let roster = base_roster_agents();
        assert!(!roster.is_empty());
        assert_eq!(roster.len(), embedded_agent_names().len());
        for a in roster {
            assert!(a.body.starts_with("---"), "agent {}", a.name);
            assert!(
                a.body.lines().any(|l| l.starts_with("description: ")),
                "agent {}",
                a.name
            );
            assert_eq!(
                a.body.matches(CORE_SECTION.trim()).count(),
                1,
                "agent {}",
                a.name
            );
        }
    }

    #[test]
    fn with_core_is_idempotent_with_and_without_frontmatter() {
        let body = "---\nname: ext\n---\nDo things.";
        let out = with_core(&with_core(body));
        assert_eq!(out.matches(CORE_SECTION.trim()).count(), 1);
        assert!(out.starts_with("---\nname: ext"));
        assert!(out.trim_end().ends_with("Do things."));
        assert_eq!(with_core("plain").matches(CORE_SECTION.trim()).count(), 1);
    }
}
