//! Permission broker and proposal workflow.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PermissionKind {
    FileRead,
    FileWrite,
    Network,
    GitClone,
    GitPush,
    CommandExec,
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionRequest {
    pub id: String,
    pub kind: PermissionKind,
    pub target: String,
    pub reason: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionDecision {
    AllowOnce,
    AllowAlways,
    DenyOnce,
    DenyAlways,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalState {
    Proposed,
    Approved,
    Denied,
    Applied,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub request: PermissionRequest,
    pub state: ProposalState,
    pub decision: Option<PermissionDecision>,
}

#[derive(Debug, Default)]
pub struct PermissionBroker {
    rules: BTreeMap<(PermissionKind, String), bool>, // true=allow, false=deny
    proposals: Vec<Proposal>,
}

impl PermissionBroker {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn request(&mut self, request: PermissionRequest) -> &Proposal {
        let key = (request.kind.clone(), request.target.clone());
        let (state, decision) = match self.rules.get(&key).copied() {
            Some(true) => (ProposalState::Approved, Some(PermissionDecision::AllowAlways)),
            Some(false) => (ProposalState::Denied, Some(PermissionDecision::DenyAlways)),
            None => (ProposalState::Proposed, None),
        };
        self.proposals.push(Proposal { request, state, decision });
        self.proposals.last().expect("just pushed")
    }

    pub fn decide(&mut self, request_id: &str, decision: PermissionDecision) -> Result<(), String> {
        let proposal = self
            .proposals
            .iter_mut()
            .find(|p| p.request.id == request_id)
            .ok_or_else(|| format!("unknown proposal '{request_id}'"))?;
        proposal.decision = Some(decision);
        match decision {
            PermissionDecision::AllowOnce => {
                proposal.state = ProposalState::Approved;
            }
            PermissionDecision::AllowAlways => {
                proposal.state = ProposalState::Approved;
                self.rules.insert((proposal.request.kind.clone(), proposal.request.target.clone()), true);
            }
            PermissionDecision::DenyOnce => {
                proposal.state = ProposalState::Denied;
            }
            PermissionDecision::DenyAlways => {
                proposal.state = ProposalState::Denied;
                self.rules.insert((proposal.request.kind.clone(), proposal.request.target.clone()), false);
            }
        }
        Ok(())
    }

    pub fn mark_applied(&mut self, request_id: &str) -> Result<(), String> {
        let proposal = self
            .proposals
            .iter_mut()
            .find(|p| p.request.id == request_id)
            .ok_or_else(|| format!("unknown proposal '{request_id}'"))?;
        if proposal.state != ProposalState::Approved {
            return Err("proposal is not approved".to_string());
        }
        proposal.state = ProposalState::Applied;
        Ok(())
    }

    pub fn mark_failed(&mut self, request_id: &str) -> Result<(), String> {
        let proposal = self
            .proposals
            .iter_mut()
            .find(|p| p.request.id == request_id)
            .ok_or_else(|| format!("unknown proposal '{request_id}'"))?;
        proposal.state = ProposalState::Failed;
        Ok(())
    }

    #[must_use]
    pub fn proposals(&self) -> &[Proposal] {
        &self.proposals
    }

    #[must_use]
    pub fn pending(&self) -> Vec<&Proposal> {
        self.proposals.iter().filter(|p| p.state == ProposalState::Proposed).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(id: &str) -> PermissionRequest {
        PermissionRequest {
            id: id.into(),
            kind: PermissionKind::GitClone,
            target: "https://example.com/repo.git".into(),
            reason: "clone requested repo".into(),
        }
    }

    #[test]
    fn proposal_requires_decision_then_can_apply() {
        let mut broker = PermissionBroker::new();
        let p = broker.request(req("1"));
        assert_eq!(p.state, ProposalState::Proposed);
        broker.decide("1", PermissionDecision::AllowOnce).unwrap();
        broker.mark_applied("1").unwrap();
        assert_eq!(broker.proposals()[0].state, ProposalState::Applied);
    }

    #[test]
    fn allow_always_persists_rule() {
        let mut broker = PermissionBroker::new();
        broker.request(req("1"));
        broker.decide("1", PermissionDecision::AllowAlways).unwrap();
        let p2 = broker.request(req("2"));
        assert_eq!(p2.state, ProposalState::Approved);
    }
}
