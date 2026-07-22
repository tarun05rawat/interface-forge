use std::collections::HashSet;

use crate::model::InterfaceSpec;

pub fn validate_spec(spec: &InterfaceSpec) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    let mut controller_ids = HashSet::new();
    let mut controller_names = HashSet::new();

    for controller in &spec.controllers {
        if !controller_ids.insert(controller.id) {
            errors.push(format!(
                "Duplicate controller id {} for controller '{}'",
                controller.id, controller.name
            ));
        }

        if !controller_names.insert(controller.name.as_str()) {
            errors.push(format!(
                "Duplicate controller name '{}'",
                controller.name
            ));
        }
    }

    let mut topic_ids = HashSet::new();
    let mut signal_names = HashSet::new();

    for signal in &spec.signals {
        if !controller_names.contains(signal.controller.as_str()) {
            errors.push(format!(
                "Signal '{}' references unknown controller '{}'",
                signal.name, signal.controller
            ));
        }

        if !topic_ids.insert(signal.topic_id) {
            errors.push(format!(
                "Duplicate topic id {} for signal '{}'",
                signal.topic_id, signal.name
            ));
        }

        if !signal_names.insert(signal.name.as_str()) {
            errors.push(format!("Duplicate signal name '{}'", signal.name));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
