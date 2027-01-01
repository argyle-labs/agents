use plugin_toolkit::abi::AgentRegistration;
use plugin_toolkit::serde_json;

pub const PROVIDER_NAME: &str = "argyle-labs/agents";

pub fn registration() -> serde_json::Result<AgentRegistration> {
    Ok(AgentRegistration {
        name: PROVIDER_NAME.to_string(),
        agents_json: serde_json::to_string(&crate::embedded::base_roster_agents())?,
        hooks_json: "[]".to_string(),
        skills_json: "[]".to_string(),
        commands_json: serde_json::to_string(&crate::commands::base_roster_commands())?,
        prompt_fragments_json: "[]".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn len(json: &str) -> usize {
        serde_json::from_str::<Vec<serde_json::Value>>(json)
            .unwrap()
            .len()
    }

    #[test]
    fn registration_carries_whole_roster() {
        let reg = registration().unwrap();
        assert_eq!(reg.name, PROVIDER_NAME);
        assert_eq!(
            len(&reg.agents_json),
            crate::embedded::base_roster_agents().len()
        );
        assert_eq!(
            len(&reg.commands_json),
            crate::commands::base_roster_commands().len()
        );
        assert_eq!(
            len(&reg.hooks_json) + len(&reg.skills_json) + len(&reg.prompt_fragments_json),
            0
        );
    }
}
