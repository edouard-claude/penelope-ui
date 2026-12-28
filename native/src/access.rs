//! Le téléphone ne transmet que les métadonnées de la commande à ce pont.
use penelope_companion::{
    device::Method,
    phone_access::{self, HostRoute},
};

#[uniffi::remote(Enum)]
pub enum HostRoute {
    Checking,
    Unpaired,
    Offline,
    Vps,
    CatchingUp,
    Mac,
    Control,
}

#[derive(uniffi::Record)]
pub struct AccessPlan {
    pub limited: bool,
    pub command: bool,
    pub decision: bool,
    pub deposit: bool,
    pub biometric_reason: String,
    pub deadline_ms: u32,
}

#[derive(uniffi::Enum)]
pub enum AccessResult {
    Allowed { plan: AccessPlan },
    Denied { reason: String },
}

#[uniffi::export]
fn host_route(unpaired: bool, state: String, control: bool) -> HostRoute {
    HostRoute::resolve(unpaired, &state, control)
}

#[uniffi::export]
fn closes_settings(
    route: HostRoute,
    controlling: bool,
    commanding: bool,
    consulting: bool,
) -> bool {
    route.closes_settings(controlling, commanding, consulting)
}

#[uniffi::export]
fn prepare_access(
    route: HostRoute,
    name: String,
    controlling: bool,
    in_call: bool,
    document: bool,
    budget: i64,
) -> AccessResult {
    match route.prepare(&name, controlling, in_call) {
        Err(reason) => AccessResult::Denied {
            reason: reason.into(),
        },
        Ok(method) => AccessResult::Allowed {
            plan: AccessPlan {
                limited: method.needs_biometry(),
                command: method.is_command(),
                decision: method == Method::Decide,
                deposit: method == Method::Deposit,
                biometric_reason: method.biometric_reason().into(),
                deadline_ms: phone_access::deadline_ms(document, budget),
            },
        },
    }
}

use penelope_companion::decision::{self, DecisionStep};

#[uniffi::remote(Enum)]
pub enum DecisionStep {
    Issue { seconds: u32 },
    Verify,
    Forward,
    Refused,
    Denied,
}

#[uniffi::export]
fn decision_step(
    name: String,
    granted: bool,
    legacy: bool,
    has_key: bool,
    fresh: bool,
) -> DecisionStep {
    decision::step(&name, granted, legacy, has_key, fresh)
}
#[uniffi::export]
fn decision_challenge() -> String {
    decision::CHALLENGE.into()
}
#[uniffi::export]
fn decision_submit() -> String {
    decision::SUBMIT.into()
}
#[uniffi::export]
fn is_decision(name: String) -> bool {
    decision::is_decision(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_keeps_every_method_and_its_scope() {
        for &method in Method::ALL {
            let AccessResult::Allowed { plan } = prepare_access(
                HostRoute::Control,
                method.wire().into(),
                true,
                false,
                false,
                25_000,
            ) else {
                panic!("méthode absente du pont : {}", method.wire())
            };
            assert_eq!(plan.biometric_reason, method.biometric_reason());
            assert_eq!(plan.limited, method.grant() != "settings");
            assert_eq!(plan.decision, method == Method::Decide);
            assert_eq!(plan.deposit, method == Method::Deposit);
            assert_eq!(plan.command, method.is_command());
        }
    }
}
