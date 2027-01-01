use crate::def::Contribution;

include!(concat!(env!("OUT_DIR"), "/embedded_commands.rs"));

pub fn base_roster_commands() -> Vec<Contribution> {
    embedded_command_names()
        .iter()
        .filter_map(|name| {
            Some(Contribution {
                name: name.to_string(),
                body: embedded_command(name)?.to_string(),
                origin: "embedded".to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_roster_commands_match_embedded_names() {
        let cmds = base_roster_commands();
        assert_eq!(cmds.len(), embedded_command_names().len());
        assert!(
            cmds.iter()
                .all(|c| !c.name.is_empty() && !c.name.contains(' '))
        );
    }
}
