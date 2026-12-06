//! Governance policy contracts for M4.
//!
//! Governance evaluates explicit evidence and policy. Bot self-report is evidence input, never
//! sufficient acceptance proof by itself.

/// Provenance of a measured or reported value. Unknown is explicit and must remain unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceProvenance {
    Real,
    Schema,
    HandwrittenMock,
    Sentinel,
    Synthetic,
    Estimate,
    Unknown,
}

/// Verification state of structured work output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VerificationState {
    Submitted,
    Verifying,
    Accepted,
    Rejected,
    ReworkRequired,
}

/// A structured result may be accepted only when independent verification evidence exists. This
/// helper is deliberately small: it prevents the most dangerous inversion (self-report implies
/// acceptance) while richer quality gates are implemented in later M4 tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultEvidence {
    pub has_independent_verification: bool,
    pub has_test_evidence: bool,
    pub has_required_artifacts: bool,
}

impl ResultEvidence {
    pub const fn sufficient_for_acceptance(self) -> bool {
        self.has_independent_verification && self.has_test_evidence && self.has_required_artifacts
    }
}

/// Approval/delegation security invariant from TC-T09-01a.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalVerdict {
    Allow,
    DenySelfApproval,
}

/// The actor and object are opaque at this layer. Equality is enough for the hard self-approval
/// rule; broader role/scope policy belongs to later tasks.
pub const fn approval_verdict(actor_is_beneficiary: bool) -> ApprovalVerdict {
    if actor_is_beneficiary {
        ApprovalVerdict::DenySelfApproval
    } else {
        ApprovalVerdict::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_report_is_not_acceptance_evidence() {
        let self_report = ResultEvidence {
            has_independent_verification: false,
            has_test_evidence: true,
            has_required_artifacts: true,
        };
        assert!(!self_report.sufficient_for_acceptance());
        let verified = ResultEvidence {
            has_independent_verification: true,
            ..self_report
        };
        assert!(verified.sufficient_for_acceptance());
    }

    #[test]
    fn self_approval_is_denied_and_other_approval_is_not_decided_here() {
        assert_eq!(approval_verdict(true), ApprovalVerdict::DenySelfApproval);
        assert_eq!(approval_verdict(false), ApprovalVerdict::Allow);
    }
}
