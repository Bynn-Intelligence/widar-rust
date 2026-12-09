//! Generated from https://api.widar.com/openapi.json. Do not edit.

use serde_json::Value;

use crate::{Answer, CallOptions, Client, Error, Operation, Resource};

/// Every operation of the API.
pub static OPERATIONS: &[Operation] = &[
    Operation {
        id: "access_requests.create",
        method: "POST",
        path: "/v1/access_requests",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "access_requests.deny",
        method: "POST",
        path: "/v1/access_requests/{access_request_id}/deny",
        path_params: &["access_request_id"],
        public: false,
    },
    Operation {
        id: "access_requests.get",
        method: "GET",
        path: "/v1/access_requests/{access_request_id}",
        path_params: &["access_request_id"],
        public: false,
    },
    Operation {
        id: "access_requests.grant",
        method: "POST",
        path: "/v1/access_requests/{access_request_id}/grant",
        path_params: &["access_request_id"],
        public: false,
    },
    Operation {
        id: "access_requests.list",
        method: "GET",
        path: "/v1/access_requests",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "access_requests.request",
        method: "POST",
        path: "/v1/public/trust_pages/{slug}/access_requests",
        path_params: &["slug"],
        public: true,
    },
    Operation {
        id: "access_requests.revoke",
        method: "POST",
        path: "/v1/access_requests/{access_request_id}/revoke",
        path_params: &["access_request_id"],
        public: false,
    },
    Operation {
        id: "accreditations.apply",
        method: "POST",
        path: "/v1/accreditations",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "accreditations.get",
        method: "GET",
        path: "/v1/accreditations/{accreditation_id}",
        path_params: &["accreditation_id"],
        public: false,
    },
    Operation {
        id: "accreditations.list",
        method: "GET",
        path: "/v1/accreditations",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "accreditations.renew",
        method: "POST",
        path: "/v1/accreditations/{accreditation_id}/renew",
        path_params: &["accreditation_id"],
        public: false,
    },
    Operation {
        id: "accreditations.reply",
        method: "POST",
        path: "/v1/accreditations/{accreditation_id}/messages",
        path_params: &["accreditation_id"],
        public: false,
    },
    Operation {
        id: "accreditations.usage",
        method: "GET",
        path: "/v1/accreditations/usage",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "addons.list",
        method: "GET",
        path: "/v1/billing/addons",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "agent_payments.create",
        method: "POST",
        path: "/v1/agent_payments",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "agent_payments.get",
        method: "GET",
        path: "/v1/agent_payments/{agent_payment_id}",
        path_params: &["agent_payment_id"],
        public: false,
    },
    Operation {
        id: "agent_payments.list",
        method: "GET",
        path: "/v1/agent_payments",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "agent_prompts.get",
        method: "GET",
        path: "/v1/agent_prompts/{name}",
        path_params: &["name"],
        public: false,
    },
    Operation {
        id: "agent_prompts.list",
        method: "GET",
        path: "/v1/agent_prompts",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "alert_rules.create",
        method: "POST",
        path: "/v1/alert_rules",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "alert_rules.delete",
        method: "DELETE",
        path: "/v1/alert_rules/{alert_rule_id}",
        path_params: &["alert_rule_id"],
        public: false,
    },
    Operation {
        id: "alert_rules.list",
        method: "GET",
        path: "/v1/alert_rules",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "alert_rules.preview",
        method: "GET",
        path: "/v1/alert_rules/{alert_rule_id}/preview",
        path_params: &["alert_rule_id"],
        public: false,
    },
    Operation {
        id: "alert_rules.update",
        method: "PATCH",
        path: "/v1/alert_rules/{alert_rule_id}",
        path_params: &["alert_rule_id"],
        public: false,
    },
    Operation {
        id: "api_logs.get",
        method: "GET",
        path: "/v1/request_logs/{request_id}",
        path_params: &["request_id"],
        public: false,
    },
    Operation {
        id: "api_logs.list",
        method: "GET",
        path: "/v1/request_logs",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "assistant_actions.confirm",
        method: "POST",
        path: "/v1/assistant/actions/{action_id}/confirm",
        path_params: &["action_id"],
        public: false,
    },
    Operation {
        id: "assistant_actions.reject",
        method: "POST",
        path: "/v1/assistant/actions/{action_id}/reject",
        path_params: &["action_id"],
        public: false,
    },
    Operation {
        id: "attestation_measurements.create",
        method: "POST",
        path: "/v1/systems/{system_id}/attestation_measurements",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "attestation_measurements.delete",
        method: "DELETE",
        path: "/v1/systems/{system_id}/attestation_measurements/{measurement_id}",
        path_params: &["system_id", "measurement_id"],
        public: false,
    },
    Operation {
        id: "attestation_measurements.list",
        method: "GET",
        path: "/v1/systems/{system_id}/attestation_measurements",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "attestations.create",
        method: "POST",
        path: "/v1/certificates/attestations",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "badge.get",
        method: "GET",
        path: "/v1/badge",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "badge.status",
        method: "GET",
        path: "/v1/public/badges/{badge_id}",
        path_params: &["badge_id"],
        public: true,
    },
    Operation {
        id: "badge.update",
        method: "PATCH",
        path: "/v1/badge",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "billing.get",
        method: "GET",
        path: "/v1/billing",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "billing_activity.list",
        method: "GET",
        path: "/v1/billing/activity",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "certificate_log.consistency_proof",
        method: "GET",
        path: "/v1/public/certificate_log/proofs/consistency",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "certificate_log.get",
        method: "GET",
        path: "/v1/public/certificate_log/entries/{index}",
        path_params: &["index"],
        public: true,
    },
    Operation {
        id: "certificate_log.head",
        method: "GET",
        path: "/v1/public/certificate_log/head",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "certificate_log.inclusion_proof",
        method: "GET",
        path: "/v1/public/certificate_log/proofs/inclusion",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "certificate_log.list",
        method: "GET",
        path: "/v1/public/certificate_log/entries",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "certificates.attestation_nonce",
        method: "POST",
        path: "/v1/certificates/attestation_nonce",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "certificates.create",
        method: "POST",
        path: "/v1/certificates",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "certificates.download",
        method: "GET",
        path: "/v1/certificates/{certificate_id}/chain",
        path_params: &["certificate_id"],
        public: false,
    },
    Operation {
        id: "certificates.get",
        method: "GET",
        path: "/v1/certificates/{certificate_id}",
        path_params: &["certificate_id"],
        public: false,
    },
    Operation {
        id: "certificates.list",
        method: "GET",
        path: "/v1/certificates",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "certificates.renew",
        method: "POST",
        path: "/v1/certificates/{certificate_id}/renew",
        path_params: &["certificate_id"],
        public: false,
    },
    Operation {
        id: "certificates.revoke",
        method: "POST",
        path: "/v1/certificates/{certificate_id}/revoke",
        path_params: &["certificate_id"],
        public: false,
    },
    Operation {
        id: "checkout_sessions.create",
        method: "POST",
        path: "/v1/checkout_sessions",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "classifications.create",
        method: "POST",
        path: "/v1/classifications",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "compliance.export",
        method: "GET",
        path: "/v1/compliance/export",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "compliance.get",
        method: "GET",
        path: "/v1/compliance",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "compliance_alerts.acknowledge",
        method: "POST",
        path: "/v1/compliance/alerts/{compliance_alert_id}/acknowledge",
        path_params: &["compliance_alert_id"],
        public: false,
    },
    Operation {
        id: "compliance_alerts.list",
        method: "GET",
        path: "/v1/compliance/alerts",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "compliance_checks.get",
        method: "GET",
        path: "/v1/compliance/checks/{compliance_check_id}",
        path_params: &["compliance_check_id"],
        public: false,
    },
    Operation {
        id: "compliance_checks.list",
        method: "GET",
        path: "/v1/compliance/checks",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "compliance_checks.run",
        method: "POST",
        path: "/v1/compliance/checks/{compliance_check_id}/run",
        path_params: &["compliance_check_id"],
        public: false,
    },
    Operation {
        id: "compliance_checks.update",
        method: "PATCH",
        path: "/v1/compliance/checks/{compliance_check_id}",
        path_params: &["compliance_check_id"],
        public: false,
    },
    Operation {
        id: "compliance_packs.list",
        method: "GET",
        path: "/v1/compliance/packs",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "compliance_packs.update",
        method: "PATCH",
        path: "/v1/compliance/packs/{system_id}",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "compliance_tasks.close",
        method: "POST",
        path: "/v1/compliance/tasks/{compliance_task_id}/close",
        path_params: &["compliance_task_id"],
        public: false,
    },
    Operation {
        id: "compliance_tasks.list",
        method: "GET",
        path: "/v1/compliance/tasks",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "compliance_tasks.update",
        method: "PATCH",
        path: "/v1/compliance/tasks/{compliance_task_id}",
        path_params: &["compliance_task_id"],
        public: false,
    },
    Operation {
        id: "connections.disconnect",
        method: "DELETE",
        path: "/v1/connections/{connection_id}",
        path_params: &["connection_id"],
        public: false,
    },
    Operation {
        id: "connections.list",
        method: "GET",
        path: "/v1/connections",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "conversations.ask",
        method: "POST",
        path: "/v1/assistant/messages",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "conversations.delete",
        method: "DELETE",
        path: "/v1/assistant/conversations/{conversation_id}",
        path_params: &["conversation_id"],
        public: false,
    },
    Operation {
        id: "conversations.get",
        method: "GET",
        path: "/v1/assistant/conversations/{conversation_id}",
        path_params: &["conversation_id"],
        public: false,
    },
    Operation {
        id: "conversations.list",
        method: "GET",
        path: "/v1/assistant/conversations",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "conversations.save",
        method: "PUT",
        path: "/v1/assistant/conversations/{conversation_id}",
        path_params: &["conversation_id"],
        public: false,
    },
    Operation {
        id: "credit.buy",
        method: "POST",
        path: "/v1/credit",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "detection_membership.get",
        method: "GET",
        path: "/v1/detection_membership",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "detection_membership.join",
        method: "POST",
        path: "/v1/detection_membership/join",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "detection_membership.leave",
        method: "POST",
        path: "/v1/detection_membership/leave",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "detection_membership.update",
        method: "PATCH",
        path: "/v1/detection_membership",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "detection_settings.get",
        method: "GET",
        path: "/v1/settings/detection",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "disclosure_kits.assets",
        method: "GET",
        path: "/v1/systems/{system_id}/disclosure_kit/assets",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "disclosure_kits.get",
        method: "GET",
        path: "/v1/systems/{system}/disclosure_kit",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "disclosure_kits.update",
        method: "PATCH",
        path: "/v1/systems/{system}/disclosure_kit",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "disclosure_labels.list",
        method: "GET",
        path: "/v1/public/disclosure/labels",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "domains.create",
        method: "POST",
        path: "/v1/domains",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "domains.delete",
        method: "DELETE",
        path: "/v1/domains/{domain_id}",
        path_params: &["domain_id"],
        public: false,
    },
    Operation {
        id: "domains.get",
        method: "GET",
        path: "/v1/domains/{domain_id}",
        path_params: &["domain_id"],
        public: false,
    },
    Operation {
        id: "domains.list",
        method: "GET",
        path: "/v1/domains",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "domains.validate",
        method: "POST",
        path: "/v1/domains/{domain_id}/validate",
        path_params: &["domain_id"],
        public: false,
    },
    Operation {
        id: "downloads.list",
        method: "GET",
        path: "/v1/downloads",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "enrolment_tokens.create",
        method: "POST",
        path: "/v1/systems/{system}/enrolment_tokens",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "enrolment_tokens.list",
        method: "GET",
        path: "/v1/enrolment_tokens",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "enrolment_tokens.revoke",
        method: "POST",
        path: "/v1/enrolment_tokens/{enrolment_token_id}/revoke",
        path_params: &["enrolment_token_id"],
        public: false,
    },
    Operation {
        id: "event_types.list",
        method: "GET",
        path: "/v1/event_types",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "events.get",
        method: "GET",
        path: "/v1/events/{event_id}",
        path_params: &["event_id"],
        public: false,
    },
    Operation {
        id: "events.list",
        method: "GET",
        path: "/v1/events",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "events.stream",
        method: "GET",
        path: "/v1/realtime",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "evidence_packs.compare",
        method: "GET",
        path: "/v1/evidence_packs/{evidence_pack_id}/compare",
        path_params: &["evidence_pack_id"],
        public: false,
    },
    Operation {
        id: "evidence_packs.compare_versions",
        method: "GET",
        path: "/v1/systems/{system_id}/evidence_packs/compare",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "evidence_packs.download",
        method: "GET",
        path: "/v1/evidence_packs/{evidence_pack_id}/download",
        path_params: &["evidence_pack_id"],
        public: false,
    },
    Operation {
        id: "evidence_packs.generate",
        method: "POST",
        path: "/v1/systems/{system}/evidence_packs/generate",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "evidence_packs.get",
        method: "GET",
        path: "/v1/evidence_packs/{evidence_pack_id}",
        path_params: &["evidence_pack_id"],
        public: false,
    },
    Operation {
        id: "evidence_packs.list",
        method: "GET",
        path: "/v1/evidence_packs",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "evidence_packs.list_versions",
        method: "GET",
        path: "/v1/systems/{system}/evidence_packs",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "evidence_packs.share",
        method: "POST",
        path: "/v1/evidence_packs/{evidence_pack_id}/share",
        path_params: &["evidence_pack_id"],
        public: false,
    },
    Operation {
        id: "evidence_record.download",
        method: "GET",
        path: "/v1/systems/{system}/evidence_record/download",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "evidence_record.get",
        method: "GET",
        path: "/v1/systems/{system}/evidence_record",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "evidence_record.share",
        method: "POST",
        path: "/v1/systems/{system}/evidence_record/share",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "evidence_shares.list",
        method: "GET",
        path: "/v1/evidence_packs/{evidence_pack_id}/shares",
        path_params: &["evidence_pack_id"],
        public: false,
    },
    Operation {
        id: "evidence_shares.open",
        method: "GET",
        path: "/v1/public/shares/{token}",
        path_params: &["token"],
        public: true,
    },
    Operation {
        id: "evidence_shares.revoke",
        method: "POST",
        path: "/v1/evidence_packs/{evidence_pack_id}/shares/{share_id}/revoke",
        path_params: &["evidence_pack_id", "share_id"],
        public: false,
    },
    Operation {
        id: "evidence_shares.view",
        method: "GET",
        path: "/v1/public/shares/{token}/view",
        path_params: &["token"],
        public: true,
    },
    Operation {
        id: "external_schemes.list",
        method: "GET",
        path: "/v1/external_schemes",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "external_schemes.list_public",
        method: "GET",
        path: "/v1/public/external_schemes",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "held_items.list",
        method: "GET",
        path: "/v1/billing/held_items",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "hosted_manifests.get",
        method: "GET",
        path: "/v1/public/manifests/{public_id}",
        path_params: &["public_id"],
        public: true,
    },
    Operation {
        id: "install_manifests.create",
        method: "POST",
        path: "/v1/installs/{install_id}/manifests",
        path_params: &["install_id"],
        public: true,
    },
    Operation {
        id: "install_signatures.create",
        method: "POST",
        path: "/v1/installs/{install_id}/signatures",
        path_params: &["install_id"],
        public: true,
    },
    Operation {
        id: "installs.enrol",
        method: "POST",
        path: "/v1/installs/enrol",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "installs.get",
        method: "GET",
        path: "/v1/installs/{install_id}",
        path_params: &["install_id"],
        public: false,
    },
    Operation {
        id: "installs.keys",
        method: "GET",
        path: "/v1/installs/{install_id}/keys",
        path_params: &["install_id"],
        public: true,
    },
    Operation {
        id: "installs.list",
        method: "GET",
        path: "/v1/installs",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "installs.records",
        method: "POST",
        path: "/v1/installs/{install_id}/records",
        path_params: &["install_id"],
        public: true,
    },
    Operation {
        id: "installs.register",
        method: "POST",
        path: "/v1/installs",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "installs.report",
        method: "POST",
        path: "/v1/installs/{install_id}/reports",
        path_params: &["install_id"],
        public: true,
    },
    Operation {
        id: "interop_verifications.create",
        method: "POST",
        path: "/v1/public/interop/verifications",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "invites.list",
        method: "GET",
        path: "/v1/invites",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "key_check.get",
        method: "GET",
        path: "/v1/key_check",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "keys.create",
        method: "POST",
        path: "/v1/keys",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "keys.list",
        method: "GET",
        path: "/v1/keys",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "keys.revoke",
        method: "DELETE",
        path: "/v1/keys/{key_id}",
        path_params: &["key_id"],
        public: false,
    },
    Operation {
        id: "keys.roll",
        method: "POST",
        path: "/v1/keys/{key_id}/roll",
        path_params: &["key_id"],
        public: false,
    },
    Operation {
        id: "keys.update",
        method: "PATCH",
        path: "/v1/keys/{key_id}",
        path_params: &["key_id"],
        public: false,
    },
    Operation {
        id: "legal_entity.get",
        method: "GET",
        path: "/v1/legal_entity",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "legal_entity.submit",
        method: "POST",
        path: "/v1/legal_entity/submit",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "legal_entity.update",
        method: "PATCH",
        path: "/v1/legal_entity",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "legal_entity.withdraw",
        method: "POST",
        path: "/v1/legal_entity/withdraw",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "legal_entity_messages.reply",
        method: "POST",
        path: "/v1/legal_entity/messages",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "licensees.create",
        method: "POST",
        path: "/v1/systems/{system_id}/licensees",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "licensees.list",
        method: "GET",
        path: "/v1/systems/{system_id}/licensees",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "manifests.create",
        method: "POST",
        path: "/v1/manifests",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "manifests.download",
        method: "GET",
        path: "/v1/manifests/{manifest_id}/c2pa",
        path_params: &["manifest_id"],
        public: false,
    },
    Operation {
        id: "manifests.get",
        method: "GET",
        path: "/v1/manifests/{manifest_id}",
        path_params: &["manifest_id"],
        public: false,
    },
    Operation {
        id: "mark_records.get",
        method: "GET",
        path: "/v1/mark_records/{mark_record_id}",
        path_params: &["mark_record_id"],
        public: false,
    },
    Operation {
        id: "mark_records.list",
        method: "GET",
        path: "/v1/mark_records",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "marking.export",
        method: "GET",
        path: "/v1/marking/export",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "marking_batches.create",
        method: "POST",
        path: "/v1/marking_batches",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "marking_batches.download",
        method: "GET",
        path: "/v1/marking_batches/{marking_batch_id}/download",
        path_params: &["marking_batch_id"],
        public: false,
    },
    Operation {
        id: "marking_batches.get",
        method: "GET",
        path: "/v1/marking_batches/{marking_batch_id}",
        path_params: &["marking_batch_id"],
        public: false,
    },
    Operation {
        id: "marking_batches.list",
        method: "GET",
        path: "/v1/marking_batches",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "marking_failures.get",
        method: "GET",
        path: "/v1/marking_failures/{failure_id}",
        path_params: &["failure_id"],
        public: false,
    },
    Operation {
        id: "marking_failures.list",
        method: "GET",
        path: "/v1/marking_failures",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "marking_failures.resolve",
        method: "POST",
        path: "/v1/marking_failures/{marking_failure_id}/resolve",
        path_params: &["marking_failure_id"],
        public: false,
    },
    Operation {
        id: "marking_stats.get",
        method: "GET",
        path: "/v1/marking/stats",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "markings.create",
        method: "POST",
        path: "/v1/markings",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "mcp_server.get",
        method: "GET",
        path: "/v1/mcp_server",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "member_listing.get",
        method: "GET",
        path: "/v1/member_listing",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "member_listing.publish",
        method: "POST",
        path: "/v1/member_listing/publish",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "member_listing.submit",
        method: "POST",
        path: "/v1/member_listing/submit",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "member_listing.unpublish",
        method: "POST",
        path: "/v1/member_listing/unpublish",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "member_listing.update",
        method: "PATCH",
        path: "/v1/member_listing",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "member_listing.withdraw",
        method: "POST",
        path: "/v1/member_listing/withdraw",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "member_sign_ins.list",
        method: "GET",
        path: "/v1/members/sign_ins",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "members.get",
        method: "GET",
        path: "/v1/public/members/{slug}",
        path_params: &["slug"],
        public: true,
    },
    Operation {
        id: "members.list",
        method: "GET",
        path: "/v1/public/members",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "overview.get",
        method: "GET",
        path: "/v1/overview",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "partner_brand.get",
        method: "GET",
        path: "/v1/partner/brand",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "partner_brand.update",
        method: "PATCH",
        path: "/v1/partner/brand",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "partner_revenue_share.get",
        method: "GET",
        path: "/v1/partner/revenue_share",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "partner_revenue_share.statement",
        method: "GET",
        path: "/v1/partner/revenue_share/{period}/statement",
        path_params: &["period"],
        public: false,
    },
    Operation {
        id: "partner_workspaces.create",
        method: "POST",
        path: "/v1/partner/workspaces",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "partner_workspaces.get",
        method: "GET",
        path: "/v1/partner/workspaces/{workspace_id}",
        path_params: &["workspace_id"],
        public: false,
    },
    Operation {
        id: "partner_workspaces.list",
        method: "GET",
        path: "/v1/partner/workspaces",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "partner_workspaces.resume",
        method: "POST",
        path: "/v1/partner/workspaces/{workspace_id}/resume",
        path_params: &["workspace_id"],
        public: false,
    },
    Operation {
        id: "partner_workspaces.suspend",
        method: "POST",
        path: "/v1/partner/workspaces/{workspace_id}/suspend",
        path_params: &["workspace_id"],
        public: false,
    },
    Operation {
        id: "plan.change",
        method: "POST",
        path: "/v1/billing/plan",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "plan.preview",
        method: "GET",
        path: "/v1/billing/plan/preview",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "plans.list",
        method: "GET",
        path: "/v1/plans",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "plugin_keys.create",
        method: "POST",
        path: "/v1/plugin_keys",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "plugin_keys.list",
        method: "GET",
        path: "/v1/plugin_keys",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "plugin_keys.revoke",
        method: "POST",
        path: "/v1/plugin_keys/{plugin_key_id}/revoke",
        path_params: &["plugin_key_id"],
        public: false,
    },
    Operation {
        id: "plugin_keys.roll",
        method: "POST",
        path: "/v1/plugin_keys/{plugin_key_id}/roll",
        path_params: &["plugin_key_id"],
        public: false,
    },
    Operation {
        id: "policies.compare",
        method: "GET",
        path: "/v1/systems/{system}/policies/compare",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "policies.create",
        method: "POST",
        path: "/v1/systems/{system}/policies",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "policies.discard",
        method: "DELETE",
        path: "/v1/policies/{policy_id}",
        path_params: &["policy_id"],
        public: false,
    },
    Operation {
        id: "policies.get",
        method: "GET",
        path: "/v1/policies/{policie_id}",
        path_params: &["policie_id"],
        public: false,
    },
    Operation {
        id: "policies.list",
        method: "GET",
        path: "/v1/systems/{system}/policies",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "policies.publish",
        method: "POST",
        path: "/v1/policies/{policy_id}/publish",
        path_params: &["policy_id"],
        public: false,
    },
    Operation {
        id: "policies.update",
        method: "PATCH",
        path: "/v1/policies/{policy_id}",
        path_params: &["policy_id"],
        public: false,
    },
    Operation {
        id: "public_verifications.create",
        method: "POST",
        path: "/v1/public/verifications",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "public_verifications.feedback",
        method: "POST",
        path: "/v1/public/verifications/{verification_id}/feedback",
        path_params: &["verification_id"],
        public: true,
    },
    Operation {
        id: "public_verifications.result",
        method: "GET",
        path: "/v1/public/verifications/{verification_id}/result",
        path_params: &["verification_id"],
        public: true,
    },
    Operation {
        id: "public_verify_pages.get",
        method: "GET",
        path: "/v1/public/verify_pages/{slug}",
        path_params: &["slug"],
        public: true,
    },
    Operation {
        id: "realtime.create_token",
        method: "POST",
        path: "/v1/realtime/tokens",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "receipts.download",
        method: "GET",
        path: "/v1/receipts/{receipt_id}/file",
        path_params: &["receipt_id"],
        public: false,
    },
    Operation {
        id: "receipts.get",
        method: "GET",
        path: "/v1/receipts/{receipt_id}",
        path_params: &["receipt_id"],
        public: false,
    },
    Operation {
        id: "receipts.list",
        method: "GET",
        path: "/v1/receipts",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "recover.algorithms",
        method: "GET",
        path: "/c2pa/softbinding/services/supportedAlgorithms",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "recover.by_binding",
        method: "POST",
        path: "/c2pa/softbinding/matches/byBinding",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "recover.by_binding_query",
        method: "GET",
        path: "/c2pa/softbinding/matches/byBinding",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "recover.by_content",
        method: "POST",
        path: "/c2pa/softbinding/matches/byContent",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "recover.manifest",
        method: "GET",
        path: "/c2pa/softbinding/manifests/{manifestId}",
        path_params: &["manifestId"],
        public: true,
    },
    Operation {
        id: "renewal_agents.list",
        method: "GET",
        path: "/v1/renewal_agents",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "route_reports.create",
        method: "POST",
        path: "/v1/routes/{route_id}/reports",
        path_params: &["route_id"],
        public: false,
    },
    Operation {
        id: "routes.capability_record",
        method: "GET",
        path: "/v1/public/routes/{workspace}",
        path_params: &["workspace"],
        public: true,
    },
    Operation {
        id: "routes.create",
        method: "POST",
        path: "/v1/routes",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "routes.delete",
        method: "DELETE",
        path: "/v1/routes/{route_id}",
        path_params: &["route_id"],
        public: false,
    },
    Operation {
        id: "routes.eligible",
        method: "GET",
        path: "/v1/routes/eligible",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "routes.export",
        method: "GET",
        path: "/v1/routes/export",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "routes.get",
        method: "GET",
        path: "/v1/routes/{route_id}",
        path_params: &["route_id"],
        public: false,
    },
    Operation {
        id: "routes.import",
        method: "POST",
        path: "/v1/routes/import",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "routes.list",
        method: "GET",
        path: "/v1/routes",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "routes.update",
        method: "PATCH",
        path: "/v1/routes/{route_id}",
        path_params: &["route_id"],
        public: false,
    },
    Operation {
        id: "routes.verify",
        method: "POST",
        path: "/v1/routes/{route_id}/verify",
        path_params: &["route_id"],
        public: false,
    },
    Operation {
        id: "sales_meetings.list",
        method: "GET",
        path: "/v1/sales_meetings",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "sales_meetings.slots",
        method: "GET",
        path: "/v1/sales_meetings/slots",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "search.query",
        method: "GET",
        path: "/v1/search",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_certificates.get",
        method: "GET",
        path: "/v1/settings/certificates",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_certificates.update",
        method: "PATCH",
        path: "/v1/settings/certificates",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_classify.get",
        method: "GET",
        path: "/v1/settings/classify",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_classify.update",
        method: "PATCH",
        path: "/v1/settings/classify",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_data.get",
        method: "GET",
        path: "/v1/settings/data",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_disclose.get",
        method: "GET",
        path: "/v1/settings/disclose",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_disclose.update",
        method: "PATCH",
        path: "/v1/settings/disclose",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_documents.get",
        method: "GET",
        path: "/v1/settings/documents",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_documents.update",
        method: "PATCH",
        path: "/v1/settings/documents",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_general.get",
        method: "GET",
        path: "/v1/settings/general",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_marking.get",
        method: "GET",
        path: "/v1/settings/marking",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_marking.update",
        method: "PATCH",
        path: "/v1/settings/marking",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_notifications.get",
        method: "GET",
        path: "/v1/settings/notifications",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_notifications.update",
        method: "PATCH",
        path: "/v1/settings/notifications",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_security.get",
        method: "GET",
        path: "/v1/settings/security",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_security.test",
        method: "POST",
        path: "/v1/settings/security/test",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_security.update",
        method: "PATCH",
        path: "/v1/settings/security",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_uses.get",
        method: "GET",
        path: "/v1/settings/uses",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_uses.update",
        method: "PATCH",
        path: "/v1/settings/uses",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_verify_pages.get",
        method: "GET",
        path: "/v1/settings/verify_pages",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "settings_verify_pages.update",
        method: "PATCH",
        path: "/v1/settings/verify_pages",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "setup.update",
        method: "PATCH",
        path: "/v1/setup",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "setup_steps.dismiss",
        method: "POST",
        path: "/v1/overview/setup/{step}/dismiss",
        path_params: &["step"],
        public: false,
    },
    Operation {
        id: "setup_steps.restore",
        method: "POST",
        path: "/v1/overview/setup/{step}/restore",
        path_params: &["step"],
        public: false,
    },
    Operation {
        id: "shared_results.get",
        method: "GET",
        path: "/v1/public/shared_results/{slug}",
        path_params: &["slug"],
        public: true,
    },
    Operation {
        id: "signatures.create",
        method: "POST",
        path: "/v1/signatures",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "signed_documents.get",
        method: "GET",
        path: "/v1/signed_documents/{signed_document_id}",
        path_params: &["signed_document_id"],
        public: false,
    },
    Operation {
        id: "signing_log.export",
        method: "GET",
        path: "/v1/signing_log/export",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "signing_log.list",
        method: "GET",
        path: "/v1/signing_log",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "signups.create",
        method: "POST",
        path: "/v1/signups",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "signups.verify",
        method: "POST",
        path: "/v1/signups/{signup_id}/verify",
        path_params: &["signup_id"],
        public: true,
    },
    Operation {
        id: "sso.discover",
        method: "GET",
        path: "/v1/sso/discover",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "sso.start",
        method: "POST",
        path: "/v1/sso/start",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "sso_sign_ins.list",
        method: "GET",
        path: "/v1/settings/security/sign_ins",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "support_tickets.create",
        method: "POST",
        path: "/v1/support/tickets",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "support_tickets.list",
        method: "GET",
        path: "/v1/support/tickets",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "systems.create",
        method: "POST",
        path: "/v1/systems",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "systems.get",
        method: "GET",
        path: "/v1/systems/{system_id}",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "systems.list",
        method: "GET",
        path: "/v1/systems",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "systems.retire",
        method: "POST",
        path: "/v1/systems/{system_id}/retire",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "systems.submit_validation",
        method: "POST",
        path: "/v1/systems/{system_id}/submit_validation",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "systems.update",
        method: "PATCH",
        path: "/v1/systems/{system_id}",
        path_params: &["system_id"],
        public: false,
    },
    Operation {
        id: "test_runs.create",
        method: "POST",
        path: "/v1/systems/{system}/test_runs",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "test_runs.get",
        method: "GET",
        path: "/v1/test_runs/{test_run_id}",
        path_params: &["test_run_id"],
        public: false,
    },
    Operation {
        id: "test_runs.list",
        method: "GET",
        path: "/v1/systems/{system}/test_runs",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "test_triggers.create",
        method: "POST",
        path: "/v1/test_triggers",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "timestamp_authority.get",
        method: "GET",
        path: "/v1/timestamp_authority",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "timestamps.create",
        method: "POST",
        path: "/v1/timestamps",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "timestamps.get",
        method: "GET",
        path: "/v1/timestamps/{timestamp_id}",
        path_params: &["timestamp_id"],
        public: false,
    },
    Operation {
        id: "timestamps.list",
        method: "GET",
        path: "/v1/timestamps",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "timestamps.token",
        method: "GET",
        path: "/v1/timestamps/{timestamp_id}/token",
        path_params: &["timestamp_id"],
        public: false,
    },
    Operation {
        id: "timestamps.verify",
        method: "POST",
        path: "/v1/timestamps/verify",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "trust_page.get",
        method: "GET",
        path: "/v1/trust_page",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "trust_page.publish",
        method: "POST",
        path: "/v1/trust_page/publish",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "trust_page.unpublish",
        method: "POST",
        path: "/v1/trust_page/unpublish",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "trust_page.update",
        method: "PATCH",
        path: "/v1/trust_page",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "trust_pages.get",
        method: "GET",
        path: "/v1/public/trust_pages/{slug}",
        path_params: &["slug"],
        public: true,
    },
    Operation {
        id: "tsa_certificates.list",
        method: "GET",
        path: "/v1/tsa_certificates",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "tsa_credentials.create",
        method: "POST",
        path: "/v1/tsa_credentials",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "tsa_credentials.list",
        method: "GET",
        path: "/v1/tsa_credentials",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "tsa_credentials.revoke",
        method: "POST",
        path: "/v1/tsa_credentials/{tsa_credential_id}/revoke",
        path_params: &["tsa_credential_id"],
        public: false,
    },
    Operation {
        id: "upgrade_requests.list",
        method: "GET",
        path: "/v1/upgrade_requests",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "uploads.create",
        method: "POST",
        path: "/v1/uploads",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "uploads.get",
        method: "GET",
        path: "/v1/uploads/{upload_id}",
        path_params: &["upload_id"],
        public: false,
    },
    Operation {
        id: "usage.get",
        method: "GET",
        path: "/v1/usage",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "verifications.create",
        method: "POST",
        path: "/v1/verifications",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "verifications.export",
        method: "GET",
        path: "/v1/verifications/export",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "verifications.get",
        method: "GET",
        path: "/v1/verifications/{verification_id}",
        path_params: &["verification_id"],
        public: false,
    },
    Operation {
        id: "verifications.list",
        method: "GET",
        path: "/v1/verifications",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "verifications.result",
        method: "GET",
        path: "/v1/verifications/{verification_id}/result",
        path_params: &["verification_id"],
        public: false,
    },
    Operation {
        id: "verifications.share",
        method: "POST",
        path: "/v1/verifications/{verification_id}/share",
        path_params: &["verification_id"],
        public: false,
    },
    Operation {
        id: "verifications.unshare",
        method: "DELETE",
        path: "/v1/verifications/{verification_id}/share",
        path_params: &["verification_id"],
        public: false,
    },
    Operation {
        id: "verifications.update",
        method: "PATCH",
        path: "/v1/verifications/{verification_id}",
        path_params: &["verification_id"],
        public: false,
    },
    Operation {
        id: "verify_page_feedback.list",
        method: "GET",
        path: "/v1/verify_pages/{verify_page_id}/feedback",
        path_params: &["verify_page_id"],
        public: false,
    },
    Operation {
        id: "verify_page_feedback.review",
        method: "POST",
        path: "/v1/verify_pages/{verify_page_id}/feedback/{feedback_id}/review",
        path_params: &["verify_page_id", "feedback_id"],
        public: false,
    },
    Operation {
        id: "verify_pages.check",
        method: "POST",
        path: "/v1/public/verify_pages/{slug}/verifications",
        path_params: &["slug"],
        public: true,
    },
    Operation {
        id: "verify_pages.create",
        method: "POST",
        path: "/v1/verify_pages",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "verify_pages.get",
        method: "GET",
        path: "/v1/verify_pages/{verify_page_id}",
        path_params: &["verify_page_id"],
        public: false,
    },
    Operation {
        id: "verify_pages.list",
        method: "GET",
        path: "/v1/verify_pages",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "verify_pages.publish",
        method: "POST",
        path: "/v1/verify_pages/{verify_page_id}/publish",
        path_params: &["verify_page_id"],
        public: false,
    },
    Operation {
        id: "verify_pages.unpublish",
        method: "POST",
        path: "/v1/verify_pages/{verify_page_id}/unpublish",
        path_params: &["verify_page_id"],
        public: false,
    },
    Operation {
        id: "verify_pages.update",
        method: "PATCH",
        path: "/v1/verify_pages/{verify_page_id}",
        path_params: &["verify_page_id"],
        public: false,
    },
    Operation {
        id: "watermark_keys.get",
        method: "GET",
        path: "/v1/watermark_keys/{watermark_key_id}",
        path_params: &["watermark_key_id"],
        public: false,
    },
    Operation {
        id: "watermark_keys.import",
        method: "POST",
        path: "/v1/watermark_keys/import",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "watermark_keys.import_registered",
        method: "POST",
        path: "/v1/watermark_keys/{watermark_key_id}/import",
        path_params: &["watermark_key_id"],
        public: false,
    },
    Operation {
        id: "watermark_keys.list",
        method: "GET",
        path: "/v1/systems/{system}/watermark_keys",
        path_params: &["system"],
        public: false,
    },
    Operation {
        id: "watermark_keys.list_imported",
        method: "GET",
        path: "/v1/watermark_keys",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "watermark_keys.register",
        method: "POST",
        path: "/v1/watermark_keys/register",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "watermark_keys.reply",
        method: "POST",
        path: "/v1/watermark_keys/{watermark_key_id}/messages",
        path_params: &["watermark_key_id"],
        public: false,
    },
    Operation {
        id: "watermark_keys.rotate",
        method: "POST",
        path: "/v1/watermark_keys/{watermark_key_id}/rotate",
        path_params: &["watermark_key_id"],
        public: false,
    },
    Operation {
        id: "watermark_keys.send_material",
        method: "POST",
        path: "/v1/watermark_keys/{watermark_key_id}/material",
        path_params: &["watermark_key_id"],
        public: false,
    },
    Operation {
        id: "watermark_keys.withdraw",
        method: "POST",
        path: "/v1/watermark_keys/{watermark_key_id}/withdraw",
        path_params: &["watermark_key_id"],
        public: false,
    },
    Operation {
        id: "webhook_deliveries.get",
        method: "GET",
        path: "/v1/webhook_deliveries/{delivery_id}",
        path_params: &["delivery_id"],
        public: false,
    },
    Operation {
        id: "webhook_deliveries.list",
        method: "GET",
        path: "/v1/webhook_deliveries",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "webhook_deliveries.resend",
        method: "POST",
        path: "/v1/webhook_deliveries/{delivery_id}/resend",
        path_params: &["delivery_id"],
        public: false,
    },
    Operation {
        id: "webhook_inbox.clear",
        method: "DELETE",
        path: "/v1/webhook_inbox/requests",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "webhook_inbox.get",
        method: "GET",
        path: "/v1/webhook_inbox",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "webhooks.create",
        method: "POST",
        path: "/v1/webhook_endpoints",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "webhooks.delete",
        method: "DELETE",
        path: "/v1/webhook_endpoints/{endpoint_id}",
        path_params: &["endpoint_id"],
        public: false,
    },
    Operation {
        id: "webhooks.get",
        method: "GET",
        path: "/v1/webhook_endpoints/{endpoint_id}",
        path_params: &["endpoint_id"],
        public: false,
    },
    Operation {
        id: "webhooks.health",
        method: "GET",
        path: "/v1/webhook_endpoints/health",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "webhooks.list",
        method: "GET",
        path: "/v1/webhook_endpoints",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "webhooks.public_key",
        method: "GET",
        path: "/v1/webhooks/public_key",
        path_params: &[],
        public: true,
    },
    Operation {
        id: "webhooks.recover",
        method: "POST",
        path: "/v1/webhook_endpoints/{endpoint_id}/recover",
        path_params: &["endpoint_id"],
        public: false,
    },
    Operation {
        id: "webhooks.roll_secret",
        method: "POST",
        path: "/v1/webhook_endpoints/{endpoint_id}/roll_secret",
        path_params: &["endpoint_id"],
        public: false,
    },
    Operation {
        id: "webhooks.test",
        method: "POST",
        path: "/v1/webhook_endpoints/{endpoint_id}/test",
        path_params: &["endpoint_id"],
        public: false,
    },
    Operation {
        id: "webhooks.update",
        method: "PATCH",
        path: "/v1/webhook_endpoints/{endpoint_id}",
        path_params: &["endpoint_id"],
        public: false,
    },
    Operation {
        id: "workspace.get",
        method: "GET",
        path: "/v1/workspace",
        path_params: &[],
        public: false,
    },
    Operation {
        id: "workspace_members.list",
        method: "GET",
        path: "/v1/members",
        path_params: &[],
        public: false,
    },
];

/// The `access_requests` operations.
pub struct AccessRequests<'a>(Resource<'a>);

impl AccessRequests<'_> {
    /// Ask for trust page documents: `POST /v1/access_requests`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("access_requests.create", &[], params, options)
            .await
    }

    /// Deny an access request: `POST /v1/access_requests/{access_request_id}/deny`, `params` in the body.
    pub async fn deny(
        &self,
        access_request_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "access_requests.deny",
                &[access_request_id],
                params,
                options,
            )
            .await
    }

    /// Get an access request: `GET /v1/access_requests/{access_request_id}`, `params` in the query.
    pub async fn get(
        &self,
        access_request_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("access_requests.get", &[access_request_id], params, options)
            .await
    }

    /// Grant an access request: `POST /v1/access_requests/{access_request_id}/grant`, `params` in the body.
    pub async fn grant(
        &self,
        access_request_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "access_requests.grant",
                &[access_request_id],
                params,
                options,
            )
            .await
    }

    /// List access requests: `GET /v1/access_requests`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("access_requests.list", &[], params, options)
            .await
    }

    /// Request trust page documents: `POST /v1/public/trust_pages/{slug}/access_requests`, `params` in the body.
    pub async fn request(
        &self,
        slug: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("access_requests.request", &[slug], params, options)
            .await
    }

    /// Revoke a grant: `POST /v1/access_requests/{access_request_id}/revoke`, `params` in the body.
    pub async fn revoke(
        &self,
        access_request_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "access_requests.revoke",
                &[access_request_id],
                params,
                options,
            )
            .await
    }
}

/// The `accreditations` operations.
pub struct Accreditations<'a>(Resource<'a>);

impl Accreditations<'_> {
    /// Apply for accreditation: `POST /v1/accreditations`, `params` in the body.
    pub async fn apply(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("accreditations.apply", &[], params, options)
            .await
    }

    /// Get an accreditation: `GET /v1/accreditations/{accreditation_id}`, `params` in the query.
    pub async fn get(
        &self,
        accreditation_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("accreditations.get", &[accreditation_id], params, options)
            .await
    }

    /// List accreditations: `GET /v1/accreditations`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("accreditations.list", &[], params, options)
            .await
    }

    /// Renew an accreditation: `POST /v1/accreditations/{accreditation_id}/renew`, `params` in the body.
    pub async fn renew(
        &self,
        accreditation_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("accreditations.renew", &[accreditation_id], params, options)
            .await
    }

    /// Answer staff: `POST /v1/accreditations/{accreditation_id}/messages`, `params` in the body.
    pub async fn reply(
        &self,
        accreditation_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("accreditations.reply", &[accreditation_id], params, options)
            .await
    }

    /// Read the fact-checker limits: `GET /v1/accreditations/usage`, `params` in the query.
    pub async fn usage(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("accreditations.usage", &[], params, options)
            .await
    }
}

/// The `addons` operations.
pub struct Addons<'a>(Resource<'a>);

impl Addons<'_> {
    /// List the add-ons: `GET /v1/billing/addons`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("addons.list", &[], params, options).await
    }
}

/// The `agent_payments` operations.
pub struct AgentPayments<'a>(Resource<'a>);

impl AgentPayments<'_> {
    /// Pay with a shared payment token: `POST /v1/agent_payments`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("agent_payments.create", &[], params, options)
            .await
    }

    /// Get an agent payment: `GET /v1/agent_payments/{agent_payment_id}`, `params` in the query.
    pub async fn get(
        &self,
        agent_payment_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("agent_payments.get", &[agent_payment_id], params, options)
            .await
    }

    /// List agent payments: `GET /v1/agent_payments`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("agent_payments.list", &[], params, options)
            .await
    }
}

/// The `agent_prompts` operations.
pub struct AgentPrompts<'a>(Resource<'a>);

impl AgentPrompts<'_> {
    /// Read an agent prompt: `GET /v1/agent_prompts/{name}`, `params` in the query.
    pub async fn get(
        &self,
        name: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("agent_prompts.get", &[name], params, options)
            .await
    }

    /// List the agent prompts: `GET /v1/agent_prompts`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("agent_prompts.list", &[], params, options)
            .await
    }
}

/// The `alert_rules` operations.
pub struct AlertRules<'a>(Resource<'a>);

impl AlertRules<'_> {
    /// Add an alert rule: `POST /v1/alert_rules`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("alert_rules.create", &[], params, options)
            .await
    }

    /// Delete an alert rule: `DELETE /v1/alert_rules/{alert_rule_id}`, `params` in the query.
    pub async fn delete(
        &self,
        alert_rule_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("alert_rules.delete", &[alert_rule_id], params, options)
            .await
    }

    /// List the alert rules: `GET /v1/alert_rules`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("alert_rules.list", &[], params, options).await
    }

    /// Preview an alert's email: `GET /v1/alert_rules/{alert_rule_id}/preview`, `params` in the query.
    pub async fn preview(
        &self,
        alert_rule_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("alert_rules.preview", &[alert_rule_id], params, options)
            .await
    }

    /// Change an alert rule: `PATCH /v1/alert_rules/{alert_rule_id}`, `params` in the body.
    pub async fn update(
        &self,
        alert_rule_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("alert_rules.update", &[alert_rule_id], params, options)
            .await
    }
}

/// The `api_logs` operations.
pub struct ApiLogs<'a>(Resource<'a>);

impl ApiLogs<'_> {
    /// Read an API request: `GET /v1/request_logs/{request_id}`, `params` in the query.
    pub async fn get(
        &self,
        request_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("api_logs.get", &[request_id], params, options)
            .await
    }

    /// List API requests: `GET /v1/request_logs`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("api_logs.list", &[], params, options).await
    }
}

/// The `assistant_actions` operations.
pub struct AssistantActions<'a>(Resource<'a>);

impl AssistantActions<'_> {
    /// Confirm a proposed action: `POST /v1/assistant/actions/{action_id}/confirm`, `params` in the body.
    pub async fn confirm(
        &self,
        action_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("assistant_actions.confirm", &[action_id], params, options)
            .await
    }

    /// Reject a proposed action: `POST /v1/assistant/actions/{action_id}/reject`, `params` in the body.
    pub async fn reject(
        &self,
        action_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("assistant_actions.reject", &[action_id], params, options)
            .await
    }
}

/// The `attestation_measurements` operations.
pub struct AttestationMeasurements<'a>(Resource<'a>);

impl AttestationMeasurements<'_> {
    /// Register platform software for Level 2: `POST /v1/systems/{system_id}/attestation_measurements`, `params` in the body.
    pub async fn create(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "attestation_measurements.create",
                &[system_id],
                params,
                options,
            )
            .await
    }

    /// Remove platform software for Level 2: `DELETE /v1/systems/{system_id}/attestation_measurements/{measurement_id}`, `params` in the query.
    pub async fn delete(
        &self,
        system_id: &str,
        measurement_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "attestation_measurements.delete",
                &[system_id, measurement_id],
                params,
                options,
            )
            .await
    }

    /// List platform software for Level 2: `GET /v1/systems/{system_id}/attestation_measurements`, `params` in the query.
    pub async fn list(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "attestation_measurements.list",
                &[system_id],
                params,
                options,
            )
            .await
    }
}

/// The `attestations` operations.
pub struct Attestations<'a>(Resource<'a>);

impl Attestations<'_> {
    /// Send Level 2 proof ahead: `POST /v1/certificates/attestations`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("attestations.create", &[], params, options)
            .await
    }
}

/// The `badge` operations.
pub struct Badge<'a>(Resource<'a>);

impl Badge<'_> {
    /// Read the badge: `GET /v1/badge`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("badge.get", &[], params, options).await
    }

    /// Read a badge's live state: `GET /v1/public/badges/{badge_id}`, `params` in the query.
    pub async fn status(
        &self,
        badge_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("badge.status", &[badge_id], params, options)
            .await
    }

    /// Change the badge: `PATCH /v1/badge`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("badge.update", &[], params, options).await
    }
}

/// The `billing` operations.
pub struct Billing<'a>(Resource<'a>);

impl Billing<'_> {
    /// Read billing and plan: `GET /v1/billing`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("billing.get", &[], params, options).await
    }
}

/// The `billing_activity` operations.
pub struct BillingActivity<'a>(Resource<'a>);

impl BillingActivity<'_> {
    /// List changes to billing: `GET /v1/billing/activity`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("billing_activity.list", &[], params, options)
            .await
    }
}

/// The `certificate_log` operations.
pub struct CertificateLog<'a>(Resource<'a>);

impl CertificateLog<'_> {
    /// Prove the log only grew: `GET /v1/public/certificate_log/proofs/consistency`, `params` in the query.
    pub async fn consistency_proof(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificate_log.consistency_proof", &[], params, options)
            .await
    }

    /// Get a log entry: `GET /v1/public/certificate_log/entries/{index}`, `params` in the query.
    pub async fn get(
        &self,
        index: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificate_log.get", &[index], params, options)
            .await
    }

    /// Read the signed tree head: `GET /v1/public/certificate_log/head`, `params` in the query.
    pub async fn head(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("certificate_log.head", &[], params, options)
            .await
    }

    /// Prove an entry is in the log: `GET /v1/public/certificate_log/proofs/inclusion`, `params` in the query.
    pub async fn inclusion_proof(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificate_log.inclusion_proof", &[], params, options)
            .await
    }

    /// Search the certificate log: `GET /v1/public/certificate_log/entries`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("certificate_log.list", &[], params, options)
            .await
    }
}

/// The `certificates` operations.
pub struct Certificates<'a>(Resource<'a>);

impl Certificates<'_> {
    /// Get an attestation nonce: `POST /v1/certificates/attestation_nonce`, `params` in the body.
    pub async fn attestation_nonce(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificates.attestation_nonce", &[], params, options)
            .await
    }

    /// Request a certificate: `POST /v1/certificates`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificates.create", &[], params, options)
            .await
    }

    /// Download a certificate: `GET /v1/certificates/{certificate_id}/chain`, `params` in the query.
    pub async fn download(
        &self,
        certificate_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificates.download", &[certificate_id], params, options)
            .await
    }

    /// Get a certificate: `GET /v1/certificates/{certificate_id}`, `params` in the query.
    pub async fn get(
        &self,
        certificate_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificates.get", &[certificate_id], params, options)
            .await
    }

    /// List certificates: `GET /v1/certificates`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("certificates.list", &[], params, options).await
    }

    /// Renew a certificate: `POST /v1/certificates/{certificate_id}/renew`, `params` in the body.
    pub async fn renew(
        &self,
        certificate_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificates.renew", &[certificate_id], params, options)
            .await
    }

    /// Revoke a certificate: `POST /v1/certificates/{certificate_id}/revoke`, `params` in the body.
    pub async fn revoke(
        &self,
        certificate_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("certificates.revoke", &[certificate_id], params, options)
            .await
    }
}

/// The `checkout_sessions` operations.
pub struct CheckoutSessions<'a>(Resource<'a>);

impl CheckoutSessions<'_> {
    /// Start a checkout: `POST /v1/checkout_sessions`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("checkout_sessions.create", &[], params, options)
            .await
    }
}

/// The `classifications` operations.
pub struct Classifications<'a>(Resource<'a>);

impl Classifications<'_> {
    /// Classify a text: `POST /v1/classifications`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("classifications.create", &[], params, options)
            .await
    }
}

/// The `compliance` operations.
pub struct Compliance<'a>(Resource<'a>);

impl Compliance<'_> {
    /// Export the checks: `GET /v1/compliance/export`, `params` in the query.
    pub async fn export(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("compliance.export", &[], params, options).await
    }

    /// Read the compliance center: `GET /v1/compliance`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("compliance.get", &[], params, options).await
    }
}

/// The `compliance_alerts` operations.
pub struct ComplianceAlerts<'a>(Resource<'a>);

impl ComplianceAlerts<'_> {
    /// Acknowledge an alert: `POST /v1/compliance/alerts/{compliance_alert_id}/acknowledge`, `params` in the body.
    pub async fn acknowledge(
        &self,
        compliance_alert_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "compliance_alerts.acknowledge",
                &[compliance_alert_id],
                params,
                options,
            )
            .await
    }

    /// List compliance alerts: `GET /v1/compliance/alerts`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("compliance_alerts.list", &[], params, options)
            .await
    }
}

/// The `compliance_checks` operations.
pub struct ComplianceChecks<'a>(Resource<'a>);

impl ComplianceChecks<'_> {
    /// Get a compliance check: `GET /v1/compliance/checks/{compliance_check_id}`, `params` in the query.
    pub async fn get(
        &self,
        compliance_check_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "compliance_checks.get",
                &[compliance_check_id],
                params,
                options,
            )
            .await
    }

    /// List compliance checks: `GET /v1/compliance/checks`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("compliance_checks.list", &[], params, options)
            .await
    }

    /// Run a compliance check: `POST /v1/compliance/checks/{compliance_check_id}/run`, `params` in the body.
    pub async fn run(
        &self,
        compliance_check_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "compliance_checks.run",
                &[compliance_check_id],
                params,
                options,
            )
            .await
    }

    /// Change a compliance check: `PATCH /v1/compliance/checks/{compliance_check_id}`, `params` in the body.
    pub async fn update(
        &self,
        compliance_check_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "compliance_checks.update",
                &[compliance_check_id],
                params,
                options,
            )
            .await
    }
}

/// The `compliance_packs` operations.
pub struct CompliancePacks<'a>(Resource<'a>);

impl CompliancePacks<'_> {
    /// List compliance packs: `GET /v1/compliance/packs`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("compliance_packs.list", &[], params, options)
            .await
    }

    /// Add or cancel the compliance pack: `PATCH /v1/compliance/packs/{system_id}`, `params` in the body.
    pub async fn update(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("compliance_packs.update", &[system_id], params, options)
            .await
    }
}

/// The `compliance_tasks` operations.
pub struct ComplianceTasks<'a>(Resource<'a>);

impl ComplianceTasks<'_> {
    /// Close a compliance task: `POST /v1/compliance/tasks/{compliance_task_id}/close`, `params` in the body.
    pub async fn close(
        &self,
        compliance_task_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "compliance_tasks.close",
                &[compliance_task_id],
                params,
                options,
            )
            .await
    }

    /// List compliance tasks: `GET /v1/compliance/tasks`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("compliance_tasks.list", &[], params, options)
            .await
    }

    /// Change a compliance task: `PATCH /v1/compliance/tasks/{compliance_task_id}`, `params` in the body.
    pub async fn update(
        &self,
        compliance_task_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "compliance_tasks.update",
                &[compliance_task_id],
                params,
                options,
            )
            .await
    }
}

/// The `connections` operations.
pub struct Connections<'a>(Resource<'a>);

impl Connections<'_> {
    /// Disconnect Slack or Teams: `DELETE /v1/connections/{connection_id}`, `params` in the query.
    pub async fn disconnect(
        &self,
        connection_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("connections.disconnect", &[connection_id], params, options)
            .await
    }

    /// List the alert connections: `GET /v1/connections`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("connections.list", &[], params, options).await
    }
}

/// The `conversations` operations.
pub struct Conversations<'a>(Resource<'a>);

impl Conversations<'_> {
    /// Ask the assistant: `POST /v1/assistant/messages`, `params` in the body.
    pub async fn ask(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("conversations.ask", &[], params, options).await
    }

    /// Delete a conversation: `DELETE /v1/assistant/conversations/{conversation_id}`, `params` in the query.
    pub async fn delete(
        &self,
        conversation_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("conversations.delete", &[conversation_id], params, options)
            .await
    }

    /// Read a conversation: `GET /v1/assistant/conversations/{conversation_id}`, `params` in the query.
    pub async fn get(
        &self,
        conversation_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("conversations.get", &[conversation_id], params, options)
            .await
    }

    /// List your conversations: `GET /v1/assistant/conversations`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("conversations.list", &[], params, options)
            .await
    }

    /// Keep a conversation: `PUT /v1/assistant/conversations/{conversation_id}`, `params` in the body.
    pub async fn save(
        &self,
        conversation_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("conversations.save", &[conversation_id], params, options)
            .await
    }
}

/// The `credit` operations.
pub struct Credit<'a>(Resource<'a>);

impl Credit<'_> {
    /// Buy credit: `POST /v1/credit`, `params` in the body.
    pub async fn buy(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("credit.buy", &[], params, options).await
    }
}

/// The `detection_membership` operations.
pub struct DetectionMembership<'a>(Resource<'a>);

impl DetectionMembership<'_> {
    /// Read the detection membership: `GET /v1/detection_membership`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("detection_membership.get", &[], params, options)
            .await
    }

    /// Join shared detection: `POST /v1/detection_membership/join`, `params` in the body.
    pub async fn join(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("detection_membership.join", &[], params, options)
            .await
    }

    /// Leave shared detection: `POST /v1/detection_membership/leave`, `params` in the body.
    pub async fn leave(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("detection_membership.leave", &[], params, options)
            .await
    }

    /// Change the detection membership: `PATCH /v1/detection_membership`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("detection_membership.update", &[], params, options)
            .await
    }
}

/// The `detection_settings` operations.
pub struct DetectionSettings<'a>(Resource<'a>);

impl DetectionSettings<'_> {
    /// Read the detection settings: `GET /v1/settings/detection`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("detection_settings.get", &[], params, options)
            .await
    }
}

/// The `disclosure_kits` operations.
pub struct DisclosureKits<'a>(Resource<'a>);

impl DisclosureKits<'_> {
    /// Download the label assets: `GET /v1/systems/{system_id}/disclosure_kit/assets`, `params` in the query.
    pub async fn assets(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("disclosure_kits.assets", &[system_id], params, options)
            .await
    }

    /// Read a disclosure kit: `GET /v1/systems/{system}/disclosure_kit`, `params` in the query.
    pub async fn get(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("disclosure_kits.get", &[system], params, options)
            .await
    }

    /// Change a disclosure kit: `PATCH /v1/systems/{system}/disclosure_kit`, `params` in the body.
    pub async fn update(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("disclosure_kits.update", &[system], params, options)
            .await
    }
}

/// The `disclosure_labels` operations.
pub struct DisclosureLabels<'a>(Resource<'a>);

impl DisclosureLabels<'_> {
    /// List the disclosure labels: `GET /v1/public/disclosure/labels`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("disclosure_labels.list", &[], params, options)
            .await
    }
}

/// The `domains` operations.
pub struct Domains<'a>(Resource<'a>);

impl Domains<'_> {
    /// Add a domain: `POST /v1/domains`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("domains.create", &[], params, options).await
    }

    /// Remove a domain: `DELETE /v1/domains/{domain_id}`, `params` in the query.
    pub async fn delete(
        &self,
        domain_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("domains.delete", &[domain_id], params, options)
            .await
    }

    /// Get a domain: `GET /v1/domains/{domain_id}`, `params` in the query.
    pub async fn get(
        &self,
        domain_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("domains.get", &[domain_id], params, options)
            .await
    }

    /// List domains: `GET /v1/domains`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("domains.list", &[], params, options).await
    }

    /// Validate a domain now: `POST /v1/domains/{domain_id}/validate`, `params` in the body.
    pub async fn validate(
        &self,
        domain_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("domains.validate", &[domain_id], params, options)
            .await
    }
}

/// The `downloads` operations.
pub struct Downloads<'a>(Resource<'a>);

impl Downloads<'_> {
    /// List downloads: `GET /v1/downloads`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("downloads.list", &[], params, options).await
    }
}

/// The `enrolment_tokens` operations.
pub struct EnrolmentTokens<'a>(Resource<'a>);

impl EnrolmentTokens<'_> {
    /// Create an enrolment token: `POST /v1/systems/{system}/enrolment_tokens`, `params` in the body.
    pub async fn create(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("enrolment_tokens.create", &[system], params, options)
            .await
    }

    /// List ACME and EST credentials: `GET /v1/enrolment_tokens`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("enrolment_tokens.list", &[], params, options)
            .await
    }

    /// Revoke an ACME or EST credential: `POST /v1/enrolment_tokens/{enrolment_token_id}/revoke`, `params` in the body.
    pub async fn revoke(
        &self,
        enrolment_token_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "enrolment_tokens.revoke",
                &[enrolment_token_id],
                params,
                options,
            )
            .await
    }
}

/// The `event_types` operations.
pub struct EventTypes<'a>(Resource<'a>);

impl EventTypes<'_> {
    /// List event types: `GET /v1/event_types`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("event_types.list", &[], params, options).await
    }
}

/// The `events` operations.
pub struct Events<'a>(Resource<'a>);

impl Events<'_> {
    /// Read an event: `GET /v1/events/{event_id}`, `params` in the query.
    pub async fn get(
        &self,
        event_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("events.get", &[event_id], params, options)
            .await
    }

    /// List events: `GET /v1/events`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("events.list", &[], params, options).await
    }

    /// Follow the live events: `GET /v1/realtime`, `params` in the query.
    pub async fn stream(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("events.stream", &[], params, options).await
    }
}

/// The `evidence_packs` operations.
pub struct EvidencePacks<'a>(Resource<'a>);

impl EvidencePacks<'_> {
    /// Compare two evidence packs: `GET /v1/evidence_packs/{evidence_pack_id}/compare`, `params` in the query.
    pub async fn compare(
        &self,
        evidence_pack_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "evidence_packs.compare",
                &[evidence_pack_id],
                params,
                options,
            )
            .await
    }

    /// Compare two versions: `GET /v1/systems/{system_id}/evidence_packs/compare`, `params` in the query.
    pub async fn compare_versions(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "evidence_packs.compare_versions",
                &[system_id],
                params,
                options,
            )
            .await
    }

    /// Download an evidence pack: `GET /v1/evidence_packs/{evidence_pack_id}/download`, `params` in the query.
    pub async fn download(
        &self,
        evidence_pack_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "evidence_packs.download",
                &[evidence_pack_id],
                params,
                options,
            )
            .await
    }

    /// Generate an evidence pack: `POST /v1/systems/{system}/evidence_packs/generate`, `params` in the body.
    pub async fn generate(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_packs.generate", &[system], params, options)
            .await
    }

    /// Get an evidence pack: `GET /v1/evidence_packs/{evidence_pack_id}`, `params` in the query.
    pub async fn get(
        &self,
        evidence_pack_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_packs.get", &[evidence_pack_id], params, options)
            .await
    }

    /// List evidence packs: `GET /v1/evidence_packs`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("evidence_packs.list", &[], params, options)
            .await
    }

    /// List a system's evidence pack versions: `GET /v1/systems/{system}/evidence_packs`, `params` in the query.
    pub async fn list_versions(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_packs.list_versions", &[system], params, options)
            .await
    }

    /// Share an evidence pack: `POST /v1/evidence_packs/{evidence_pack_id}/share`, `params` in the body.
    pub async fn share(
        &self,
        evidence_pack_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_packs.share", &[evidence_pack_id], params, options)
            .await
    }
}

/// The `evidence_record` operations.
pub struct EvidenceRecord<'a>(Resource<'a>);

impl EvidenceRecord<'_> {
    /// Download the basic evidence record: `GET /v1/systems/{system}/evidence_record/download`, `params` in the query.
    pub async fn download(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_record.download", &[system], params, options)
            .await
    }

    /// Read the basic evidence record: `GET /v1/systems/{system}/evidence_record`, `params` in the query.
    pub async fn get(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_record.get", &[system], params, options)
            .await
    }

    /// Share the basic evidence record: `POST /v1/systems/{system}/evidence_record/share`, `params` in the body.
    pub async fn share(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_record.share", &[system], params, options)
            .await
    }
}

/// The `evidence_shares` operations.
pub struct EvidenceShares<'a>(Resource<'a>);

impl EvidenceShares<'_> {
    /// List shares: `GET /v1/evidence_packs/{evidence_pack_id}/shares`, `params` in the query.
    pub async fn list(
        &self,
        evidence_pack_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_shares.list", &[evidence_pack_id], params, options)
            .await
    }

    /// Download a shared evidence export: `GET /v1/public/shares/{token}`, `params` in the query.
    pub async fn open(
        &self,
        token: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_shares.open", &[token], params, options)
            .await
    }

    /// Revoke a share: `POST /v1/evidence_packs/{evidence_pack_id}/shares/{share_id}/revoke`, `params` in the body.
    pub async fn revoke(
        &self,
        evidence_pack_id: &str,
        share_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "evidence_shares.revoke",
                &[evidence_pack_id, share_id],
                params,
                options,
            )
            .await
    }

    /// Read a shared evidence export: `GET /v1/public/shares/{token}/view`, `params` in the query.
    pub async fn view(
        &self,
        token: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("evidence_shares.view", &[token], params, options)
            .await
    }
}

/// The `external_schemes` operations.
pub struct ExternalSchemes<'a>(Resource<'a>);

impl ExternalSchemes<'_> {
    /// List the external schemes: `GET /v1/external_schemes`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("external_schemes.list", &[], params, options)
            .await
    }

    /// List the schemes widar reads: `GET /v1/public/external_schemes`, `params` in the query.
    pub async fn list_public(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("external_schemes.list_public", &[], params, options)
            .await
    }
}

/// The `held_items` operations.
pub struct HeldItems<'a>(Resource<'a>);

impl HeldItems<'_> {
    /// List held work: `GET /v1/billing/held_items`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("held_items.list", &[], params, options).await
    }
}

/// The `hosted_manifests` operations.
pub struct HostedManifests<'a>(Resource<'a>);

impl HostedManifests<'_> {
    /// Fetch a hosted manifest: `GET /v1/public/manifests/{public_id}`, `params` in the query.
    pub async fn get(
        &self,
        public_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("hosted_manifests.get", &[public_id], params, options)
            .await
    }
}

/// The `install_manifests` operations.
pub struct InstallManifests<'a>(Resource<'a>);

impl InstallManifests<'_> {
    /// Send a sidecar or self-hosted install's finished manifest for recovery: `POST /v1/installs/{install_id}/manifests`, `params` in the body.
    pub async fn create(
        &self,
        install_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("install_manifests.create", &[install_id], params, options)
            .await
    }
}

/// The `install_signatures` operations.
pub struct InstallSignatures<'a>(Resource<'a>);

impl InstallSignatures<'_> {
    /// Sign a claim's digest for a sidecar or self-hosted install with its system's certificate: `POST /v1/installs/{install_id}/signatures`, `params` in the body.
    pub async fn create(
        &self,
        install_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("install_signatures.create", &[install_id], params, options)
            .await
    }
}

/// The `installs` operations.
pub struct Installs<'a>(Resource<'a>);

impl Installs<'_> {
    /// Enrol a sidecar or a self-hosted install with an enrolment token: `POST /v1/installs/enrol`, `params` in the body.
    pub async fn enrol(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("installs.enrol", &[], params, options).await
    }

    /// Get an install: `GET /v1/installs/{install_id}`, `params` in the query.
    pub async fn get(
        &self,
        install_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("installs.get", &[install_id], params, options)
            .await
    }

    /// Fetch an install's watermark keys: `GET /v1/installs/{install_id}/keys`, `params` in the query.
    pub async fn keys(
        &self,
        install_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("installs.keys", &[install_id], params, options)
            .await
    }

    /// List installs: `GET /v1/installs`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("installs.list", &[], params, options).await
    }

    /// Send an install's output records: `POST /v1/installs/{install_id}/records`, `params` in the body.
    pub async fn records(
        &self,
        install_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("installs.records", &[install_id], params, options)
            .await
    }

    /// Register a running install: `POST /v1/installs`, `params` in the body.
    pub async fn register(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("installs.register", &[], params, options).await
    }

    /// Report an install's usage: `POST /v1/installs/{install_id}/reports`, `params` in the body.
    pub async fn report(
        &self,
        install_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("installs.report", &[install_id], params, options)
            .await
    }
}

/// The `interop_verifications` operations.
pub struct InteropVerifications<'a>(Resource<'a>);

impl InteropVerifications<'_> {
    /// Check through the interoperable endpoint: `POST /v1/public/interop/verifications`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("interop_verifications.create", &[], params, options)
            .await
    }
}

/// The `invites` operations.
pub struct Invites<'a>(Resource<'a>);

impl Invites<'_> {
    /// List the pending invitations: `GET /v1/invites`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("invites.list", &[], params, options).await
    }
}

/// The `key_check` operations.
pub struct KeyCheck<'a>(Resource<'a>);

impl KeyCheck<'_> {
    /// Check a key: `GET /v1/key_check`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("key_check.get", &[], params, options).await
    }
}

/// The `keys` operations.
pub struct Keys<'a>(Resource<'a>);

impl Keys<'_> {
    /// Create an API key: `POST /v1/keys`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("keys.create", &[], params, options).await
    }

    /// List API keys: `GET /v1/keys`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("keys.list", &[], params, options).await
    }

    /// Revoke an API key: `DELETE /v1/keys/{key_id}`, `params` in the query.
    pub async fn revoke(
        &self,
        key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("keys.revoke", &[key_id], params, options).await
    }

    /// Roll an API key: `POST /v1/keys/{key_id}/roll`, `params` in the body.
    pub async fn roll(
        &self,
        key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("keys.roll", &[key_id], params, options).await
    }

    /// Change an API key: `PATCH /v1/keys/{key_id}`, `params` in the body.
    pub async fn update(
        &self,
        key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("keys.update", &[key_id], params, options).await
    }
}

/// The `legal_entity` operations.
pub struct LegalEntity<'a>(Resource<'a>);

impl LegalEntity<'_> {
    /// Read the legal entity: `GET /v1/legal_entity`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("legal_entity.get", &[], params, options).await
    }

    /// Submit the legal entity: `POST /v1/legal_entity/submit`, `params` in the body.
    pub async fn submit(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("legal_entity.submit", &[], params, options)
            .await
    }

    /// Change the legal entity: `PATCH /v1/legal_entity`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("legal_entity.update", &[], params, options)
            .await
    }

    /// Withdraw the legal entity: `POST /v1/legal_entity/withdraw`, `params` in the body.
    pub async fn withdraw(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("legal_entity.withdraw", &[], params, options)
            .await
    }
}

/// The `legal_entity_messages` operations.
pub struct LegalEntityMessages<'a>(Resource<'a>);

impl LegalEntityMessages<'_> {
    /// Reply to staff: `POST /v1/legal_entity/messages`, `params` in the body.
    pub async fn reply(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("legal_entity_messages.reply", &[], params, options)
            .await
    }
}

/// The `licensees` operations.
pub struct Licensees<'a>(Resource<'a>);

impl Licensees<'_> {
    /// Add a licensee record: `POST /v1/systems/{system_id}/licensees`, `params` in the body.
    pub async fn create(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("licensees.create", &[system_id], params, options)
            .await
    }

    /// List licensee records: `GET /v1/systems/{system_id}/licensees`, `params` in the query.
    pub async fn list(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("licensees.list", &[system_id], params, options)
            .await
    }
}

/// The `manifests` operations.
pub struct Manifests<'a>(Resource<'a>);

impl Manifests<'_> {
    /// Send a manifest for recovery: `POST /v1/manifests`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("manifests.create", &[], params, options).await
    }

    /// Download a manifest: `GET /v1/manifests/{manifest_id}/c2pa`, `params` in the query.
    pub async fn download(
        &self,
        manifest_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("manifests.download", &[manifest_id], params, options)
            .await
    }

    /// Get a manifest: `GET /v1/manifests/{manifest_id}`, `params` in the query.
    pub async fn get(
        &self,
        manifest_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("manifests.get", &[manifest_id], params, options)
            .await
    }
}

/// The `mark_records` operations.
pub struct MarkRecords<'a>(Resource<'a>);

impl MarkRecords<'_> {
    /// Get a mark record: `GET /v1/mark_records/{mark_record_id}`, `params` in the query.
    pub async fn get(
        &self,
        mark_record_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("mark_records.get", &[mark_record_id], params, options)
            .await
    }

    /// List mark records: `GET /v1/mark_records`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("mark_records.list", &[], params, options).await
    }
}

/// The `marking` operations.
pub struct Marking<'a>(Resource<'a>);

impl Marking<'_> {
    /// Export marking volume: `GET /v1/marking/export`, `params` in the query.
    pub async fn export(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("marking.export", &[], params, options).await
    }
}

/// The `marking_batches` operations.
pub struct MarkingBatches<'a>(Resource<'a>);

impl MarkingBatches<'_> {
    /// Sign many PDFs: `POST /v1/marking_batches`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("marking_batches.create", &[], params, options)
            .await
    }

    /// Download a marking batch: `GET /v1/marking_batches/{marking_batch_id}/download`, `params` in the query.
    pub async fn download(
        &self,
        marking_batch_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "marking_batches.download",
                &[marking_batch_id],
                params,
                options,
            )
            .await
    }

    /// Get a marking batch: `GET /v1/marking_batches/{marking_batch_id}`, `params` in the query.
    pub async fn get(
        &self,
        marking_batch_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("marking_batches.get", &[marking_batch_id], params, options)
            .await
    }

    /// List batches: `GET /v1/marking_batches`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("marking_batches.list", &[], params, options)
            .await
    }
}

/// The `marking_failures` operations.
pub struct MarkingFailures<'a>(Resource<'a>);

impl MarkingFailures<'_> {
    /// Read a marking failure: `GET /v1/marking_failures/{failure_id}`, `params` in the query.
    pub async fn get(
        &self,
        failure_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("marking_failures.get", &[failure_id], params, options)
            .await
    }

    /// List marking failures: `GET /v1/marking_failures`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("marking_failures.list", &[], params, options)
            .await
    }

    /// Resolve a marking failure: `POST /v1/marking_failures/{marking_failure_id}/resolve`, `params` in the body.
    pub async fn resolve(
        &self,
        marking_failure_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "marking_failures.resolve",
                &[marking_failure_id],
                params,
                options,
            )
            .await
    }
}

/// The `marking_stats` operations.
pub struct MarkingStats<'a>(Resource<'a>);

impl MarkingStats<'_> {
    /// Read marking statistics: `GET /v1/marking/stats`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("marking_stats.get", &[], params, options).await
    }
}

/// The `markings` operations.
pub struct Markings<'a>(Resource<'a>);

impl Markings<'_> {
    /// Mark a file: `POST /v1/markings`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("markings.create", &[], params, options).await
    }
}

/// The `mcp_server` operations.
pub struct McpServer<'a>(Resource<'a>);

impl McpServer<'_> {
    /// Read the MCP server's connection: `GET /v1/mcp_server`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("mcp_server.get", &[], params, options).await
    }
}

/// The `member_listing` operations.
pub struct MemberListing<'a>(Resource<'a>);

impl MemberListing<'_> {
    /// Read the member listing: `GET /v1/member_listing`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("member_listing.get", &[], params, options)
            .await
    }

    /// Publish the listing: `POST /v1/member_listing/publish`, `params` in the body.
    pub async fn publish(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("member_listing.publish", &[], params, options)
            .await
    }

    /// Submit the listing: `POST /v1/member_listing/submit`, `params` in the body.
    pub async fn submit(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("member_listing.submit", &[], params, options)
            .await
    }

    /// Unpublish the listing: `POST /v1/member_listing/unpublish`, `params` in the body.
    pub async fn unpublish(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("member_listing.unpublish", &[], params, options)
            .await
    }

    /// Change the member listing: `PATCH /v1/member_listing`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("member_listing.update", &[], params, options)
            .await
    }

    /// Withdraw from review: `POST /v1/member_listing/withdraw`, `params` in the body.
    pub async fn withdraw(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("member_listing.withdraw", &[], params, options)
            .await
    }
}

/// The `member_sign_ins` operations.
pub struct MemberSignIns<'a>(Resource<'a>);

impl MemberSignIns<'_> {
    /// List how members sign in: `GET /v1/members/sign_ins`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("member_sign_ins.list", &[], params, options)
            .await
    }
}

/// The `members` operations.
pub struct Members<'a>(Resource<'a>);

impl Members<'_> {
    /// Get a member listing: `GET /v1/public/members/{slug}`, `params` in the query.
    pub async fn get(
        &self,
        slug: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("members.get", &[slug], params, options).await
    }

    /// List the member directory: `GET /v1/public/members`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("members.list", &[], params, options).await
    }
}

/// The `overview` operations.
pub struct Overview<'a>(Resource<'a>);

impl Overview<'_> {
    /// Read the overview: `GET /v1/overview`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("overview.get", &[], params, options).await
    }
}

/// The `partner_brand` operations.
pub struct PartnerBrand<'a>(Resource<'a>);

impl PartnerBrand<'_> {
    /// Read your brand and contract: `GET /v1/partner/brand`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("partner_brand.get", &[], params, options).await
    }

    /// Set your brand: `PATCH /v1/partner/brand`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("partner_brand.update", &[], params, options)
            .await
    }
}

/// The `partner_revenue_share` operations.
pub struct PartnerRevenueShare<'a>(Resource<'a>);

impl PartnerRevenueShare<'_> {
    /// Read your revenue share: `GET /v1/partner/revenue_share`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("partner_revenue_share.get", &[], params, options)
            .await
    }

    /// Download a statement: `GET /v1/partner/revenue_share/{period}/statement`, `params` in the query.
    pub async fn statement(
        &self,
        period: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "partner_revenue_share.statement",
                &[period],
                params,
                options,
            )
            .await
    }
}

/// The `partner_workspaces` operations.
pub struct PartnerWorkspaces<'a>(Resource<'a>);

impl PartnerWorkspaces<'_> {
    /// Add an end customer: `POST /v1/partner/workspaces`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("partner_workspaces.create", &[], params, options)
            .await
    }

    /// Read an end customer: `GET /v1/partner/workspaces/{workspace_id}`, `params` in the query.
    pub async fn get(
        &self,
        workspace_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("partner_workspaces.get", &[workspace_id], params, options)
            .await
    }

    /// List your end customers: `GET /v1/partner/workspaces`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("partner_workspaces.list", &[], params, options)
            .await
    }

    /// Resume an end customer: `POST /v1/partner/workspaces/{workspace_id}/resume`, `params` in the body.
    pub async fn resume(
        &self,
        workspace_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "partner_workspaces.resume",
                &[workspace_id],
                params,
                options,
            )
            .await
    }

    /// Suspend an end customer: `POST /v1/partner/workspaces/{workspace_id}/suspend`, `params` in the body.
    pub async fn suspend(
        &self,
        workspace_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "partner_workspaces.suspend",
                &[workspace_id],
                params,
                options,
            )
            .await
    }
}

/// The `plan` operations.
pub struct Plan<'a>(Resource<'a>);

impl Plan<'_> {
    /// Change the plan: `POST /v1/billing/plan`, `params` in the body.
    pub async fn change(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("plan.change", &[], params, options).await
    }

    /// Preview a plan change: `GET /v1/billing/plan/preview`, `params` in the query.
    pub async fn preview(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("plan.preview", &[], params, options).await
    }
}

/// The `plans` operations.
pub struct Plans<'a>(Resource<'a>);

impl Plans<'_> {
    /// List the plans and prices: `GET /v1/plans`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("plans.list", &[], params, options).await
    }
}

/// The `plugin_keys` operations.
pub struct PluginKeys<'a>(Resource<'a>);

impl PluginKeys<'_> {
    /// Create a plugin key: `POST /v1/plugin_keys`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("plugin_keys.create", &[], params, options)
            .await
    }

    /// List plugin keys: `GET /v1/plugin_keys`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("plugin_keys.list", &[], params, options).await
    }

    /// Revoke a plugin key: `POST /v1/plugin_keys/{plugin_key_id}/revoke`, `params` in the body.
    pub async fn revoke(
        &self,
        plugin_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("plugin_keys.revoke", &[plugin_key_id], params, options)
            .await
    }

    /// Roll a plugin key: `POST /v1/plugin_keys/{plugin_key_id}/roll`, `params` in the body.
    pub async fn roll(
        &self,
        plugin_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("plugin_keys.roll", &[plugin_key_id], params, options)
            .await
    }
}

/// The `policies` operations.
pub struct Policies<'a>(Resource<'a>);

impl Policies<'_> {
    /// Compare two policy versions: `GET /v1/systems/{system}/policies/compare`, `params` in the query.
    pub async fn compare(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("policies.compare", &[system], params, options)
            .await
    }

    /// Draft a policy: `POST /v1/systems/{system}/policies`, `params` in the body.
    pub async fn create(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("policies.create", &[system], params, options)
            .await
    }

    /// Discard a policy draft: `DELETE /v1/policies/{policy_id}`, `params` in the query.
    pub async fn discard(
        &self,
        policy_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("policies.discard", &[policy_id], params, options)
            .await
    }

    /// Get a policy version: `GET /v1/policies/{policie_id}`, `params` in the query.
    pub async fn get(
        &self,
        policie_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("policies.get", &[policie_id], params, options)
            .await
    }

    /// List a system's policies: `GET /v1/systems/{system}/policies`, `params` in the query.
    pub async fn list(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("policies.list", &[system], params, options)
            .await
    }

    /// Publish a policy: `POST /v1/policies/{policy_id}/publish`, `params` in the body.
    pub async fn publish(
        &self,
        policy_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("policies.publish", &[policy_id], params, options)
            .await
    }

    /// Edit a policy draft: `PATCH /v1/policies/{policy_id}`, `params` in the body.
    pub async fn update(
        &self,
        policy_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("policies.update", &[policy_id], params, options)
            .await
    }
}

/// The `public_verifications` operations.
pub struct PublicVerifications<'a>(Resource<'a>);

impl PublicVerifications<'_> {
    /// Check a file: `POST /v1/public/verifications`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("public_verifications.create", &[], params, options)
            .await
    }

    /// Report a wrong result: `POST /v1/public/verifications/{verification_id}/feedback`, `params` in the body.
    pub async fn feedback(
        &self,
        verification_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "public_verifications.feedback",
                &[verification_id],
                params,
                options,
            )
            .await
    }

    /// Get a signed result: `GET /v1/public/verifications/{verification_id}/result`, `params` in the query.
    pub async fn result(
        &self,
        verification_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "public_verifications.result",
                &[verification_id],
                params,
                options,
            )
            .await
    }
}

/// The `public_verify_pages` operations.
pub struct PublicVerifyPages<'a>(Resource<'a>);

impl PublicVerifyPages<'_> {
    /// Read a verify page: `GET /v1/public/verify_pages/{slug}`, `params` in the query.
    pub async fn get(
        &self,
        slug: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("public_verify_pages.get", &[slug], params, options)
            .await
    }
}

/// The `realtime` operations.
pub struct Realtime<'a>(Resource<'a>);

impl Realtime<'_> {
    /// Mint a realtime token: `POST /v1/realtime/tokens`, `params` in the body.
    pub async fn create_token(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("realtime.create_token", &[], params, options)
            .await
    }
}

/// The `receipts` operations.
pub struct Receipts<'a>(Resource<'a>);

impl Receipts<'_> {
    /// Download a receipt: `GET /v1/receipts/{receipt_id}/file`, `params` in the query.
    pub async fn download(
        &self,
        receipt_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("receipts.download", &[receipt_id], params, options)
            .await
    }

    /// Get a receipt: `GET /v1/receipts/{receipt_id}`, `params` in the query.
    pub async fn get(
        &self,
        receipt_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("receipts.get", &[receipt_id], params, options)
            .await
    }

    /// List receipts: `GET /v1/receipts`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("receipts.list", &[], params, options).await
    }
}

/// The `recover` operations.
pub struct Recover<'a>(Resource<'a>);

impl Recover<'_> {
    /// List the soft binding algorithms: `GET /c2pa/softbinding/services/supportedAlgorithms`, `params` in the query.
    pub async fn algorithms(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("recover.algorithms", &[], params, options)
            .await
    }

    /// Recover a credential from a binding: `POST /c2pa/softbinding/matches/byBinding`, `params` in the body.
    pub async fn by_binding(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("recover.by_binding", &[], params, options)
            .await
    }

    /// Find manifests by a soft binding value: `GET /c2pa/softbinding/matches/byBinding`, `params` in the query.
    pub async fn by_binding_query(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("recover.by_binding_query", &[], params, options)
            .await
    }

    /// Recover a credential from a file: `POST /c2pa/softbinding/matches/byContent`, `params` in the body.
    pub async fn by_content(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("recover.by_content", &[], params, options)
            .await
    }

    /// Get a recovered manifest: `GET /c2pa/softbinding/manifests/{manifestId}`, `params` in the query.
    pub async fn manifest(
        &self,
        manifest_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("recover.manifest", &[manifest_id], params, options)
            .await
    }
}

/// The `renewal_agents` operations.
pub struct RenewalAgents<'a>(Resource<'a>);

impl RenewalAgents<'_> {
    /// List renewal daemons: `GET /v1/renewal_agents`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("renewal_agents.list", &[], params, options)
            .await
    }
}

/// The `route_reports` operations.
pub struct RouteReports<'a>(Resource<'a>);

impl RouteReports<'_> {
    /// Report a route's day: `POST /v1/routes/{route_id}/reports`, `params` in the body.
    pub async fn create(
        &self,
        route_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("route_reports.create", &[route_id], params, options)
            .await
    }
}

/// The `routes` operations.
pub struct Routes<'a>(Resource<'a>);

impl Routes<'_> {
    /// Read a capability record: `GET /v1/public/routes/{workspace}`, `params` in the query.
    pub async fn capability_record(
        &self,
        workspace: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("routes.capability_record", &[workspace], params, options)
            .await
    }

    /// Add a route: `POST /v1/routes`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("routes.create", &[], params, options).await
    }

    /// Remove a route: `DELETE /v1/routes/{route_id}`, `params` in the query.
    pub async fn delete(
        &self,
        route_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("routes.delete", &[route_id], params, options)
            .await
    }

    /// Find eligible routes: `GET /v1/routes/eligible`, `params` in the query.
    pub async fn eligible(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("routes.eligible", &[], params, options).await
    }

    /// Export routes: `GET /v1/routes/export`, `params` in the query.
    pub async fn export(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("routes.export", &[], params, options).await
    }

    /// Get a route: `GET /v1/routes/{route_id}`, `params` in the query.
    pub async fn get(
        &self,
        route_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("routes.get", &[route_id], params, options)
            .await
    }

    /// Import routes: `POST /v1/routes/import`, `params` in the body.
    pub async fn import(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("routes.import", &[], params, options).await
    }

    /// List routes: `GET /v1/routes`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("routes.list", &[], params, options).await
    }

    /// Change a route: `PATCH /v1/routes/{route_id}`, `params` in the body.
    pub async fn update(
        &self,
        route_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("routes.update", &[route_id], params, options)
            .await
    }

    /// Verify a route: `POST /v1/routes/{route_id}/verify`, `params` in the body.
    pub async fn verify(
        &self,
        route_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("routes.verify", &[route_id], params, options)
            .await
    }
}

/// The `sales_meetings` operations.
pub struct SalesMeetings<'a>(Resource<'a>);

impl SalesMeetings<'_> {
    /// List meetings with sales: `GET /v1/sales_meetings`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("sales_meetings.list", &[], params, options)
            .await
    }

    /// List times to meet sales: `GET /v1/sales_meetings/slots`, `params` in the query.
    pub async fn slots(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("sales_meetings.slots", &[], params, options)
            .await
    }
}

/// The `search` operations.
pub struct Search<'a>(Resource<'a>);

impl Search<'_> {
    /// Search the workspace: `GET /v1/search`, `params` in the query.
    pub async fn query(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("search.query", &[], params, options).await
    }
}

/// The `settings_certificates` operations.
pub struct SettingsCertificates<'a>(Resource<'a>);

impl SettingsCertificates<'_> {
    /// Read the certificate settings: `GET /v1/settings/certificates`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_certificates.get", &[], params, options)
            .await
    }

    /// Change the certificate settings: `PATCH /v1/settings/certificates`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_certificates.update", &[], params, options)
            .await
    }
}

/// The `settings_classify` operations.
pub struct SettingsClassify<'a>(Resource<'a>);

impl SettingsClassify<'_> {
    /// Read the classifier defaults: `GET /v1/settings/classify`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_classify.get", &[], params, options)
            .await
    }

    /// Change the classifier defaults: `PATCH /v1/settings/classify`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_classify.update", &[], params, options)
            .await
    }
}

/// The `settings_data` operations.
pub struct SettingsData<'a>(Resource<'a>);

impl SettingsData<'_> {
    /// Read the data settings: `GET /v1/settings/data`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("settings_data.get", &[], params, options).await
    }
}

/// The `settings_disclose` operations.
pub struct SettingsDisclose<'a>(Resource<'a>);

impl SettingsDisclose<'_> {
    /// Read the disclosure defaults: `GET /v1/settings/disclose`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_disclose.get", &[], params, options)
            .await
    }

    /// Change the disclosure defaults: `PATCH /v1/settings/disclose`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_disclose.update", &[], params, options)
            .await
    }
}

/// The `settings_documents` operations.
pub struct SettingsDocuments<'a>(Resource<'a>);

impl SettingsDocuments<'_> {
    /// Read the document signing settings: `GET /v1/settings/documents`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_documents.get", &[], params, options)
            .await
    }

    /// Change the document signing settings: `PATCH /v1/settings/documents`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_documents.update", &[], params, options)
            .await
    }
}

/// The `settings_general` operations.
pub struct SettingsGeneral<'a>(Resource<'a>);

impl SettingsGeneral<'_> {
    /// Read the general settings: `GET /v1/settings/general`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_general.get", &[], params, options)
            .await
    }
}

/// The `settings_marking` operations.
pub struct SettingsMarking<'a>(Resource<'a>);

impl SettingsMarking<'_> {
    /// Read the marking defaults: `GET /v1/settings/marking`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_marking.get", &[], params, options)
            .await
    }

    /// Change the marking defaults: `PATCH /v1/settings/marking`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_marking.update", &[], params, options)
            .await
    }
}

/// The `settings_notifications` operations.
pub struct SettingsNotifications<'a>(Resource<'a>);

impl SettingsNotifications<'_> {
    /// Read the notice defaults: `GET /v1/settings/notifications`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_notifications.get", &[], params, options)
            .await
    }

    /// Change a notice default: `PATCH /v1/settings/notifications`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_notifications.update", &[], params, options)
            .await
    }
}

/// The `settings_security` operations.
pub struct SettingsSecurity<'a>(Resource<'a>);

impl SettingsSecurity<'_> {
    /// Read the sign-in settings: `GET /v1/settings/security`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_security.get", &[], params, options)
            .await
    }

    /// Test single sign-on: `POST /v1/settings/security/test`, `params` in the body.
    pub async fn test(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_security.test", &[], params, options)
            .await
    }

    /// Change the sign-in settings: `PATCH /v1/settings/security`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_security.update", &[], params, options)
            .await
    }
}

/// The `settings_uses` operations.
pub struct SettingsUses<'a>(Resource<'a>);

impl SettingsUses<'_> {
    /// Read the workspace's uses: `GET /v1/settings/uses`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("settings_uses.get", &[], params, options).await
    }

    /// Change the workspace's uses: `PATCH /v1/settings/uses`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_uses.update", &[], params, options)
            .await
    }
}

/// The `settings_verify_pages` operations.
pub struct SettingsVerifyPages<'a>(Resource<'a>);

impl SettingsVerifyPages<'_> {
    /// Read the verify page defaults: `GET /v1/settings/verify_pages`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("settings_verify_pages.get", &[], params, options)
            .await
    }

    /// Change the verify page defaults: `PATCH /v1/settings/verify_pages`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("settings_verify_pages.update", &[], params, options)
            .await
    }
}

/// The `setup` operations.
pub struct Setup<'a>(Resource<'a>);

impl Setup<'_> {
    /// Answer a setup step: `PATCH /v1/setup`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("setup.update", &[], params, options).await
    }
}

/// The `setup_steps` operations.
pub struct SetupSteps<'a>(Resource<'a>);

impl SetupSteps<'_> {
    /// Dismiss a setup step: `POST /v1/overview/setup/{step}/dismiss`, `params` in the body.
    pub async fn dismiss(
        &self,
        step: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("setup_steps.dismiss", &[step], params, options)
            .await
    }

    /// Bring back a setup step: `POST /v1/overview/setup/{step}/restore`, `params` in the body.
    pub async fn restore(
        &self,
        step: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("setup_steps.restore", &[step], params, options)
            .await
    }
}

/// The `shared_results` operations.
pub struct SharedResults<'a>(Resource<'a>);

impl SharedResults<'_> {
    /// Read a shared result: `GET /v1/public/shared_results/{slug}`, `params` in the query.
    pub async fn get(
        &self,
        slug: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("shared_results.get", &[slug], params, options)
            .await
    }
}

/// The `signatures` operations.
pub struct Signatures<'a>(Resource<'a>);

impl Signatures<'_> {
    /// Sign a digest: `POST /v1/signatures`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("signatures.create", &[], params, options).await
    }
}

/// The `signed_documents` operations.
pub struct SignedDocuments<'a>(Resource<'a>);

impl SignedDocuments<'_> {
    /// Read a signed document: `GET /v1/signed_documents/{signed_document_id}`, `params` in the query.
    pub async fn get(
        &self,
        signed_document_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "signed_documents.get",
                &[signed_document_id],
                params,
                options,
            )
            .await
    }
}

/// The `signing_log` operations.
pub struct SigningLog<'a>(Resource<'a>);

impl SigningLog<'_> {
    /// Export the signing log: `GET /v1/signing_log/export`, `params` in the query.
    pub async fn export(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("signing_log.export", &[], params, options)
            .await
    }

    /// Read the signing log: `GET /v1/signing_log`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("signing_log.list", &[], params, options).await
    }
}

/// The `signups` operations.
pub struct Signups<'a>(Resource<'a>);

impl Signups<'_> {
    /// Sign up: `POST /v1/signups`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("signups.create", &[], params, options).await
    }

    /// Verify a sign-up: `POST /v1/signups/{signup_id}/verify`, `params` in the body.
    pub async fn verify(
        &self,
        signup_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("signups.verify", &[signup_id], params, options)
            .await
    }
}

/// The `sso` operations.
pub struct Sso<'a>(Resource<'a>);

impl Sso<'_> {
    /// Find how an email signs in: `GET /v1/sso/discover`, `params` in the query.
    pub async fn discover(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("sso.discover", &[], params, options).await
    }

    /// Sign in with single sign-on: `POST /v1/sso/start`, `params` in the body.
    pub async fn start(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("sso.start", &[], params, options).await
    }
}

/// The `sso_sign_ins` operations.
pub struct SsoSignIns<'a>(Resource<'a>);

impl SsoSignIns<'_> {
    /// List single sign-on attempts: `GET /v1/settings/security/sign_ins`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("sso_sign_ins.list", &[], params, options).await
    }
}

/// The `support_tickets` operations.
pub struct SupportTickets<'a>(Resource<'a>);

impl SupportTickets<'_> {
    /// Open a support ticket: `POST /v1/support/tickets`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("support_tickets.create", &[], params, options)
            .await
    }

    /// List your support tickets: `GET /v1/support/tickets`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("support_tickets.list", &[], params, options)
            .await
    }
}

/// The `systems` operations.
pub struct Systems<'a>(Resource<'a>);

impl Systems<'_> {
    /// Create a system: `POST /v1/systems`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("systems.create", &[], params, options).await
    }

    /// Get a system: `GET /v1/systems/{system_id}`, `params` in the query.
    pub async fn get(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("systems.get", &[system_id], params, options)
            .await
    }

    /// List systems: `GET /v1/systems`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("systems.list", &[], params, options).await
    }

    /// Retire a system: `POST /v1/systems/{system_id}/retire`, `params` in the body.
    pub async fn retire(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("systems.retire", &[system_id], params, options)
            .await
    }

    /// Submit a system for validation: `POST /v1/systems/{system_id}/submit_validation`, `params` in the body.
    pub async fn submit_validation(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("systems.submit_validation", &[system_id], params, options)
            .await
    }

    /// Change a system: `PATCH /v1/systems/{system_id}`, `params` in the body.
    pub async fn update(
        &self,
        system_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("systems.update", &[system_id], params, options)
            .await
    }
}

/// The `test_runs` operations.
pub struct TestRuns<'a>(Resource<'a>);

impl TestRuns<'_> {
    /// Start a test run: `POST /v1/systems/{system}/test_runs`, `params` in the body.
    pub async fn create(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("test_runs.create", &[system], params, options)
            .await
    }

    /// Get a test run: `GET /v1/test_runs/{test_run_id}`, `params` in the query.
    pub async fn get(
        &self,
        test_run_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("test_runs.get", &[test_run_id], params, options)
            .await
    }

    /// List test runs: `GET /v1/systems/{system}/test_runs`, `params` in the query.
    pub async fn list(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("test_runs.list", &[system], params, options)
            .await
    }
}

/// The `test_triggers` operations.
pub struct TestTriggers<'a>(Resource<'a>);

impl TestTriggers<'_> {
    /// Trigger a sample event: `POST /v1/test_triggers`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("test_triggers.create", &[], params, options)
            .await
    }
}

/// The `timestamp_authority` operations.
pub struct TimestampAuthority<'a>(Resource<'a>);

impl TimestampAuthority<'_> {
    /// Read the timestamp endpoint: `GET /v1/timestamp_authority`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("timestamp_authority.get", &[], params, options)
            .await
    }
}

/// The `timestamps` operations.
pub struct Timestamps<'a>(Resource<'a>);

impl Timestamps<'_> {
    /// Timestamp a hash: a classical token, a post-quantum one, or both: `POST /v1/timestamps`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("timestamps.create", &[], params, options).await
    }

    /// Get a timestamp: `GET /v1/timestamps/{timestamp_id}`, `params` in the query.
    pub async fn get(
        &self,
        timestamp_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("timestamps.get", &[timestamp_id], params, options)
            .await
    }

    /// List timestamps: `GET /v1/timestamps`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("timestamps.list", &[], params, options).await
    }

    /// Download a timestamp token: `GET /v1/timestamps/{timestamp_id}/token`, `params` in the query.
    pub async fn token(
        &self,
        timestamp_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("timestamps.token", &[timestamp_id], params, options)
            .await
    }

    /// Verify a timestamp token against widar's roots: `POST /v1/timestamps/verify`, `params` in the body.
    pub async fn verify(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("timestamps.verify", &[], params, options).await
    }
}

/// The `trust_page` operations.
pub struct TrustPage<'a>(Resource<'a>);

impl TrustPage<'_> {
    /// Read the trust page: `GET /v1/trust_page`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("trust_page.get", &[], params, options).await
    }

    /// Publish the trust page: `POST /v1/trust_page/publish`, `params` in the body.
    pub async fn publish(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("trust_page.publish", &[], params, options)
            .await
    }

    /// Unpublish the trust page: `POST /v1/trust_page/unpublish`, `params` in the body.
    pub async fn unpublish(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("trust_page.unpublish", &[], params, options)
            .await
    }

    /// Change the trust page: `PATCH /v1/trust_page`, `params` in the body.
    pub async fn update(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("trust_page.update", &[], params, options).await
    }
}

/// The `trust_pages` operations.
pub struct TrustPages<'a>(Resource<'a>);

impl TrustPages<'_> {
    /// Read a trust page: `GET /v1/public/trust_pages/{slug}`, `params` in the query.
    pub async fn get(
        &self,
        slug: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("trust_pages.get", &[slug], params, options)
            .await
    }
}

/// The `tsa_certificates` operations.
pub struct TsaCertificates<'a>(Resource<'a>);

impl TsaCertificates<'_> {
    /// List the TSA certificates: `GET /v1/tsa_certificates`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("tsa_certificates.list", &[], params, options)
            .await
    }
}

/// The `tsa_credentials` operations.
pub struct TsaCredentials<'a>(Resource<'a>);

impl TsaCredentials<'_> {
    /// Create a TSA credential: `POST /v1/tsa_credentials`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("tsa_credentials.create", &[], params, options)
            .await
    }

    /// List TSA credentials: `GET /v1/tsa_credentials`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("tsa_credentials.list", &[], params, options)
            .await
    }

    /// Revoke a TSA credential: `POST /v1/tsa_credentials/{tsa_credential_id}/revoke`, `params` in the body.
    pub async fn revoke(
        &self,
        tsa_credential_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "tsa_credentials.revoke",
                &[tsa_credential_id],
                params,
                options,
            )
            .await
    }
}

/// The `upgrade_requests` operations.
pub struct UpgradeRequests<'a>(Resource<'a>);

impl UpgradeRequests<'_> {
    /// List upgrade requests: `GET /v1/upgrade_requests`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("upgrade_requests.list", &[], params, options)
            .await
    }
}

/// The `uploads` operations.
pub struct Uploads<'a>(Resource<'a>);

impl Uploads<'_> {
    /// Upload files: `POST /v1/uploads`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("uploads.create", &[], params, options).await
    }

    /// Read an upload: `GET /v1/uploads/{upload_id}`, `params` in the query.
    pub async fn get(
        &self,
        upload_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("uploads.get", &[upload_id], params, options)
            .await
    }
}

/// The `usage` operations.
pub struct Usage<'a>(Resource<'a>);

impl Usage<'_> {
    /// Read usage: `GET /v1/usage`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("usage.get", &[], params, options).await
    }
}

/// The `verifications` operations.
pub struct Verifications<'a>(Resource<'a>);

impl Verifications<'_> {
    /// Verify a file: `POST /v1/verifications`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verifications.create", &[], params, options)
            .await
    }

    /// Export verifications: `GET /v1/verifications/export`, `params` in the query.
    pub async fn export(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verifications.export", &[], params, options)
            .await
    }

    /// Get a verification: `GET /v1/verifications/{verification_id}`, `params` in the query.
    pub async fn get(
        &self,
        verification_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verifications.get", &[verification_id], params, options)
            .await
    }

    /// List verifications: `GET /v1/verifications`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("verifications.list", &[], params, options)
            .await
    }

    /// Get the signed result: `GET /v1/verifications/{verification_id}/result`, `params` in the query.
    pub async fn result(
        &self,
        verification_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verifications.result", &[verification_id], params, options)
            .await
    }

    /// Share a result: `POST /v1/verifications/{verification_id}/share`, `params` in the body.
    pub async fn share(
        &self,
        verification_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verifications.share", &[verification_id], params, options)
            .await
    }

    /// Stop sharing a verification's result: `DELETE /v1/verifications/{verification_id}/share`, `params` in the query.
    pub async fn unshare(
        &self,
        verification_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verifications.unshare", &[verification_id], params, options)
            .await
    }

    /// Change a verification's notes: `PATCH /v1/verifications/{verification_id}`, `params` in the body.
    pub async fn update(
        &self,
        verification_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verifications.update", &[verification_id], params, options)
            .await
    }
}

/// The `verify_page_feedback` operations.
pub struct VerifyPageFeedback<'a>(Resource<'a>);

impl VerifyPageFeedback<'_> {
    /// List reports of a wrong result: `GET /v1/verify_pages/{verify_page_id}/feedback`, `params` in the query.
    pub async fn list(
        &self,
        verify_page_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "verify_page_feedback.list",
                &[verify_page_id],
                params,
                options,
            )
            .await
    }

    /// Mark a report reviewed: `POST /v1/verify_pages/{verify_page_id}/feedback/{feedback_id}/review`, `params` in the body.
    pub async fn review(
        &self,
        verify_page_id: &str,
        feedback_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "verify_page_feedback.review",
                &[verify_page_id, feedback_id],
                params,
                options,
            )
            .await
    }
}

/// The `verify_pages` operations.
pub struct VerifyPages<'a>(Resource<'a>);

impl VerifyPages<'_> {
    /// Check against a verify page: `POST /v1/public/verify_pages/{slug}/verifications`, `params` in the body.
    pub async fn check(
        &self,
        slug: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verify_pages.check", &[slug], params, options)
            .await
    }

    /// Create a system's verify page: `POST /v1/verify_pages`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verify_pages.create", &[], params, options)
            .await
    }

    /// Get a verify page: `GET /v1/verify_pages/{verify_page_id}`, `params` in the query.
    pub async fn get(
        &self,
        verify_page_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verify_pages.get", &[verify_page_id], params, options)
            .await
    }

    /// List verify pages: `GET /v1/verify_pages`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("verify_pages.list", &[], params, options).await
    }

    /// Publish a verify page: `POST /v1/verify_pages/{verify_page_id}/publish`, `params` in the body.
    pub async fn publish(
        &self,
        verify_page_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verify_pages.publish", &[verify_page_id], params, options)
            .await
    }

    /// Unpublish a verify page: `POST /v1/verify_pages/{verify_page_id}/unpublish`, `params` in the body.
    pub async fn unpublish(
        &self,
        verify_page_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verify_pages.unpublish", &[verify_page_id], params, options)
            .await
    }

    /// Change a verify page: `PATCH /v1/verify_pages/{verify_page_id}`, `params` in the body.
    pub async fn update(
        &self,
        verify_page_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("verify_pages.update", &[verify_page_id], params, options)
            .await
    }
}

/// The `watermark_keys` operations.
pub struct WatermarkKeys<'a>(Resource<'a>);

impl WatermarkKeys<'_> {
    /// Get a watermark key: `GET /v1/watermark_keys/{watermark_key_id}`, `params` in the query.
    pub async fn get(
        &self,
        watermark_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("watermark_keys.get", &[watermark_key_id], params, options)
            .await
    }

    /// Import a key for attribution: `POST /v1/watermark_keys/import`, `params` in the body.
    pub async fn import(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("watermark_keys.import", &[], params, options)
            .await
    }

    /// Move a registered key to attribution: `POST /v1/watermark_keys/{watermark_key_id}/import`, `params` in the body.
    pub async fn import_registered(
        &self,
        watermark_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "watermark_keys.import_registered",
                &[watermark_key_id],
                params,
                options,
            )
            .await
    }

    /// List a system's watermark keys: `GET /v1/systems/{system}/watermark_keys`, `params` in the query.
    pub async fn list(
        &self,
        system: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("watermark_keys.list", &[system], params, options)
            .await
    }

    /// List registered and imported keys: `GET /v1/watermark_keys`, `params` in the query.
    pub async fn list_imported(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("watermark_keys.list_imported", &[], params, options)
            .await
    }

    /// Register a key for detection: `POST /v1/watermark_keys/register`, `params` in the body.
    pub async fn register(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("watermark_keys.register", &[], params, options)
            .await
    }

    /// Reply to staff: `POST /v1/watermark_keys/{watermark_key_id}/messages`, `params` in the body.
    pub async fn reply(
        &self,
        watermark_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("watermark_keys.reply", &[watermark_key_id], params, options)
            .await
    }

    /// Rotate a watermark key: `POST /v1/watermark_keys/{watermark_key_id}/rotate`, `params` in the body.
    pub async fn rotate(
        &self,
        watermark_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "watermark_keys.rotate",
                &[watermark_key_id],
                params,
                options,
            )
            .await
    }

    /// Send the wrapped key: `POST /v1/watermark_keys/{watermark_key_id}/material`, `params` in the body.
    pub async fn send_material(
        &self,
        watermark_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "watermark_keys.send_material",
                &[watermark_key_id],
                params,
                options,
            )
            .await
    }

    /// Withdraw a key: `POST /v1/watermark_keys/{watermark_key_id}/withdraw`, `params` in the body.
    pub async fn withdraw(
        &self,
        watermark_key_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call(
                "watermark_keys.withdraw",
                &[watermark_key_id],
                params,
                options,
            )
            .await
    }
}

/// The `webhook_deliveries` operations.
pub struct WebhookDeliveries<'a>(Resource<'a>);

impl WebhookDeliveries<'_> {
    /// Get a webhook delivery: `GET /v1/webhook_deliveries/{delivery_id}`, `params` in the query.
    pub async fn get(
        &self,
        delivery_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhook_deliveries.get", &[delivery_id], params, options)
            .await
    }

    /// List webhook deliveries: `GET /v1/webhook_deliveries`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("webhook_deliveries.list", &[], params, options)
            .await
    }

    /// Resend a delivery: `POST /v1/webhook_deliveries/{delivery_id}/resend`, `params` in the body.
    pub async fn resend(
        &self,
        delivery_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhook_deliveries.resend", &[delivery_id], params, options)
            .await
    }
}

/// The `webhook_inbox` operations.
pub struct WebhookInbox<'a>(Resource<'a>);

impl WebhookInbox<'_> {
    /// Clear the webhook inbox: `DELETE /v1/webhook_inbox/requests`, `params` in the query.
    pub async fn clear(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhook_inbox.clear", &[], params, options)
            .await
    }

    /// Read the webhook inbox: `GET /v1/webhook_inbox`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("webhook_inbox.get", &[], params, options).await
    }
}

/// The `webhooks` operations.
pub struct Webhooks<'a>(Resource<'a>);

impl Webhooks<'_> {
    /// Create a webhook endpoint: `POST /v1/webhook_endpoints`, `params` in the body.
    pub async fn create(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("webhooks.create", &[], params, options).await
    }

    /// Delete a webhook endpoint: `DELETE /v1/webhook_endpoints/{endpoint_id}`, `params` in the query.
    pub async fn delete(
        &self,
        endpoint_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhooks.delete", &[endpoint_id], params, options)
            .await
    }

    /// Get a webhook endpoint: `GET /v1/webhook_endpoints/{endpoint_id}`, `params` in the query.
    pub async fn get(
        &self,
        endpoint_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhooks.get", &[endpoint_id], params, options)
            .await
    }

    /// Read webhook health: `GET /v1/webhook_endpoints/health`, `params` in the query.
    pub async fn health(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0.call("webhooks.health", &[], params, options).await
    }

    /// List webhook endpoints: `GET /v1/webhook_endpoints`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("webhooks.list", &[], params, options).await
    }

    /// Read the webhook public key: `GET /v1/webhooks/public_key`, `params` in the query.
    pub async fn public_key(
        &self,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhooks.public_key", &[], params, options)
            .await
    }

    /// Resend missed deliveries: `POST /v1/webhook_endpoints/{endpoint_id}/recover`, `params` in the body.
    pub async fn recover(
        &self,
        endpoint_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhooks.recover", &[endpoint_id], params, options)
            .await
    }

    /// Roll a webhook secret: `POST /v1/webhook_endpoints/{endpoint_id}/roll_secret`, `params` in the body.
    pub async fn roll_secret(
        &self,
        endpoint_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhooks.roll_secret", &[endpoint_id], params, options)
            .await
    }

    /// Send a test event: `POST /v1/webhook_endpoints/{endpoint_id}/test`, `params` in the body.
    pub async fn test(
        &self,
        endpoint_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhooks.test", &[endpoint_id], params, options)
            .await
    }

    /// Change a webhook endpoint: `PATCH /v1/webhook_endpoints/{endpoint_id}`, `params` in the body.
    pub async fn update(
        &self,
        endpoint_id: &str,
        params: Option<Value>,
        options: CallOptions,
    ) -> Result<Answer, Error> {
        self.0
            .call("webhooks.update", &[endpoint_id], params, options)
            .await
    }
}

/// The `workspace` operations.
pub struct Workspace<'a>(Resource<'a>);

impl Workspace<'_> {
    /// Read the workspace: `GET /v1/workspace`, `params` in the query.
    pub async fn get(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0.call("workspace.get", &[], params, options).await
    }
}

/// The `workspace_members` operations.
pub struct WorkspaceMembers<'a>(Resource<'a>);

impl WorkspaceMembers<'_> {
    /// List the members: `GET /v1/members`, `params` in the query.
    pub async fn list(&self, params: Option<Value>, options: CallOptions) -> Result<Answer, Error> {
        self.0
            .call("workspace_members.list", &[], params, options)
            .await
    }
}

impl Client {
    /// The `access_requests` operations.
    pub fn access_requests(&self) -> AccessRequests<'_> {
        AccessRequests(Resource { client: self })
    }
    /// The `accreditations` operations.
    pub fn accreditations(&self) -> Accreditations<'_> {
        Accreditations(Resource { client: self })
    }
    /// The `addons` operations.
    pub fn addons(&self) -> Addons<'_> {
        Addons(Resource { client: self })
    }
    /// The `agent_payments` operations.
    pub fn agent_payments(&self) -> AgentPayments<'_> {
        AgentPayments(Resource { client: self })
    }
    /// The `agent_prompts` operations.
    pub fn agent_prompts(&self) -> AgentPrompts<'_> {
        AgentPrompts(Resource { client: self })
    }
    /// The `alert_rules` operations.
    pub fn alert_rules(&self) -> AlertRules<'_> {
        AlertRules(Resource { client: self })
    }
    /// The `api_logs` operations.
    pub fn api_logs(&self) -> ApiLogs<'_> {
        ApiLogs(Resource { client: self })
    }
    /// The `assistant_actions` operations.
    pub fn assistant_actions(&self) -> AssistantActions<'_> {
        AssistantActions(Resource { client: self })
    }
    /// The `attestation_measurements` operations.
    pub fn attestation_measurements(&self) -> AttestationMeasurements<'_> {
        AttestationMeasurements(Resource { client: self })
    }
    /// The `attestations` operations.
    pub fn attestations(&self) -> Attestations<'_> {
        Attestations(Resource { client: self })
    }
    /// The `badge` operations.
    pub fn badge(&self) -> Badge<'_> {
        Badge(Resource { client: self })
    }
    /// The `billing` operations.
    pub fn billing(&self) -> Billing<'_> {
        Billing(Resource { client: self })
    }
    /// The `billing_activity` operations.
    pub fn billing_activity(&self) -> BillingActivity<'_> {
        BillingActivity(Resource { client: self })
    }
    /// The `certificate_log` operations.
    pub fn certificate_log(&self) -> CertificateLog<'_> {
        CertificateLog(Resource { client: self })
    }
    /// The `certificates` operations.
    pub fn certificates(&self) -> Certificates<'_> {
        Certificates(Resource { client: self })
    }
    /// The `checkout_sessions` operations.
    pub fn checkout_sessions(&self) -> CheckoutSessions<'_> {
        CheckoutSessions(Resource { client: self })
    }
    /// The `classifications` operations.
    pub fn classifications(&self) -> Classifications<'_> {
        Classifications(Resource { client: self })
    }
    /// The `compliance` operations.
    pub fn compliance(&self) -> Compliance<'_> {
        Compliance(Resource { client: self })
    }
    /// The `compliance_alerts` operations.
    pub fn compliance_alerts(&self) -> ComplianceAlerts<'_> {
        ComplianceAlerts(Resource { client: self })
    }
    /// The `compliance_checks` operations.
    pub fn compliance_checks(&self) -> ComplianceChecks<'_> {
        ComplianceChecks(Resource { client: self })
    }
    /// The `compliance_packs` operations.
    pub fn compliance_packs(&self) -> CompliancePacks<'_> {
        CompliancePacks(Resource { client: self })
    }
    /// The `compliance_tasks` operations.
    pub fn compliance_tasks(&self) -> ComplianceTasks<'_> {
        ComplianceTasks(Resource { client: self })
    }
    /// The `connections` operations.
    pub fn connections(&self) -> Connections<'_> {
        Connections(Resource { client: self })
    }
    /// The `conversations` operations.
    pub fn conversations(&self) -> Conversations<'_> {
        Conversations(Resource { client: self })
    }
    /// The `credit` operations.
    pub fn credit(&self) -> Credit<'_> {
        Credit(Resource { client: self })
    }
    /// The `detection_membership` operations.
    pub fn detection_membership(&self) -> DetectionMembership<'_> {
        DetectionMembership(Resource { client: self })
    }
    /// The `detection_settings` operations.
    pub fn detection_settings(&self) -> DetectionSettings<'_> {
        DetectionSettings(Resource { client: self })
    }
    /// The `disclosure_kits` operations.
    pub fn disclosure_kits(&self) -> DisclosureKits<'_> {
        DisclosureKits(Resource { client: self })
    }
    /// The `disclosure_labels` operations.
    pub fn disclosure_labels(&self) -> DisclosureLabels<'_> {
        DisclosureLabels(Resource { client: self })
    }
    /// The `domains` operations.
    pub fn domains(&self) -> Domains<'_> {
        Domains(Resource { client: self })
    }
    /// The `downloads` operations.
    pub fn downloads(&self) -> Downloads<'_> {
        Downloads(Resource { client: self })
    }
    /// The `enrolment_tokens` operations.
    pub fn enrolment_tokens(&self) -> EnrolmentTokens<'_> {
        EnrolmentTokens(Resource { client: self })
    }
    /// The `event_types` operations.
    pub fn event_types(&self) -> EventTypes<'_> {
        EventTypes(Resource { client: self })
    }
    /// The `events` operations.
    pub fn events(&self) -> Events<'_> {
        Events(Resource { client: self })
    }
    /// The `evidence_packs` operations.
    pub fn evidence_packs(&self) -> EvidencePacks<'_> {
        EvidencePacks(Resource { client: self })
    }
    /// The `evidence_record` operations.
    pub fn evidence_record(&self) -> EvidenceRecord<'_> {
        EvidenceRecord(Resource { client: self })
    }
    /// The `evidence_shares` operations.
    pub fn evidence_shares(&self) -> EvidenceShares<'_> {
        EvidenceShares(Resource { client: self })
    }
    /// The `external_schemes` operations.
    pub fn external_schemes(&self) -> ExternalSchemes<'_> {
        ExternalSchemes(Resource { client: self })
    }
    /// The `held_items` operations.
    pub fn held_items(&self) -> HeldItems<'_> {
        HeldItems(Resource { client: self })
    }
    /// The `hosted_manifests` operations.
    pub fn hosted_manifests(&self) -> HostedManifests<'_> {
        HostedManifests(Resource { client: self })
    }
    /// The `install_manifests` operations.
    pub fn install_manifests(&self) -> InstallManifests<'_> {
        InstallManifests(Resource { client: self })
    }
    /// The `install_signatures` operations.
    pub fn install_signatures(&self) -> InstallSignatures<'_> {
        InstallSignatures(Resource { client: self })
    }
    /// The `installs` operations.
    pub fn installs(&self) -> Installs<'_> {
        Installs(Resource { client: self })
    }
    /// The `interop_verifications` operations.
    pub fn interop_verifications(&self) -> InteropVerifications<'_> {
        InteropVerifications(Resource { client: self })
    }
    /// The `invites` operations.
    pub fn invites(&self) -> Invites<'_> {
        Invites(Resource { client: self })
    }
    /// The `key_check` operations.
    pub fn key_check(&self) -> KeyCheck<'_> {
        KeyCheck(Resource { client: self })
    }
    /// The `keys` operations.
    pub fn keys(&self) -> Keys<'_> {
        Keys(Resource { client: self })
    }
    /// The `legal_entity` operations.
    pub fn legal_entity(&self) -> LegalEntity<'_> {
        LegalEntity(Resource { client: self })
    }
    /// The `legal_entity_messages` operations.
    pub fn legal_entity_messages(&self) -> LegalEntityMessages<'_> {
        LegalEntityMessages(Resource { client: self })
    }
    /// The `licensees` operations.
    pub fn licensees(&self) -> Licensees<'_> {
        Licensees(Resource { client: self })
    }
    /// The `manifests` operations.
    pub fn manifests(&self) -> Manifests<'_> {
        Manifests(Resource { client: self })
    }
    /// The `mark_records` operations.
    pub fn mark_records(&self) -> MarkRecords<'_> {
        MarkRecords(Resource { client: self })
    }
    /// The `marking` operations.
    pub fn marking(&self) -> Marking<'_> {
        Marking(Resource { client: self })
    }
    /// The `marking_batches` operations.
    pub fn marking_batches(&self) -> MarkingBatches<'_> {
        MarkingBatches(Resource { client: self })
    }
    /// The `marking_failures` operations.
    pub fn marking_failures(&self) -> MarkingFailures<'_> {
        MarkingFailures(Resource { client: self })
    }
    /// The `marking_stats` operations.
    pub fn marking_stats(&self) -> MarkingStats<'_> {
        MarkingStats(Resource { client: self })
    }
    /// The `markings` operations.
    pub fn markings(&self) -> Markings<'_> {
        Markings(Resource { client: self })
    }
    /// The `mcp_server` operations.
    pub fn mcp_server(&self) -> McpServer<'_> {
        McpServer(Resource { client: self })
    }
    /// The `member_listing` operations.
    pub fn member_listing(&self) -> MemberListing<'_> {
        MemberListing(Resource { client: self })
    }
    /// The `member_sign_ins` operations.
    pub fn member_sign_ins(&self) -> MemberSignIns<'_> {
        MemberSignIns(Resource { client: self })
    }
    /// The `members` operations.
    pub fn members(&self) -> Members<'_> {
        Members(Resource { client: self })
    }
    /// The `overview` operations.
    pub fn overview(&self) -> Overview<'_> {
        Overview(Resource { client: self })
    }
    /// The `partner_brand` operations.
    pub fn partner_brand(&self) -> PartnerBrand<'_> {
        PartnerBrand(Resource { client: self })
    }
    /// The `partner_revenue_share` operations.
    pub fn partner_revenue_share(&self) -> PartnerRevenueShare<'_> {
        PartnerRevenueShare(Resource { client: self })
    }
    /// The `partner_workspaces` operations.
    pub fn partner_workspaces(&self) -> PartnerWorkspaces<'_> {
        PartnerWorkspaces(Resource { client: self })
    }
    /// The `plan` operations.
    pub fn plan(&self) -> Plan<'_> {
        Plan(Resource { client: self })
    }
    /// The `plans` operations.
    pub fn plans(&self) -> Plans<'_> {
        Plans(Resource { client: self })
    }
    /// The `plugin_keys` operations.
    pub fn plugin_keys(&self) -> PluginKeys<'_> {
        PluginKeys(Resource { client: self })
    }
    /// The `policies` operations.
    pub fn policies(&self) -> Policies<'_> {
        Policies(Resource { client: self })
    }
    /// The `public_verifications` operations.
    pub fn public_verifications(&self) -> PublicVerifications<'_> {
        PublicVerifications(Resource { client: self })
    }
    /// The `public_verify_pages` operations.
    pub fn public_verify_pages(&self) -> PublicVerifyPages<'_> {
        PublicVerifyPages(Resource { client: self })
    }
    /// The `realtime` operations.
    pub fn realtime(&self) -> Realtime<'_> {
        Realtime(Resource { client: self })
    }
    /// The `receipts` operations.
    pub fn receipts(&self) -> Receipts<'_> {
        Receipts(Resource { client: self })
    }
    /// The `recover` operations.
    pub fn recover(&self) -> Recover<'_> {
        Recover(Resource { client: self })
    }
    /// The `renewal_agents` operations.
    pub fn renewal_agents(&self) -> RenewalAgents<'_> {
        RenewalAgents(Resource { client: self })
    }
    /// The `route_reports` operations.
    pub fn route_reports(&self) -> RouteReports<'_> {
        RouteReports(Resource { client: self })
    }
    /// The `routes` operations.
    pub fn routes(&self) -> Routes<'_> {
        Routes(Resource { client: self })
    }
    /// The `sales_meetings` operations.
    pub fn sales_meetings(&self) -> SalesMeetings<'_> {
        SalesMeetings(Resource { client: self })
    }
    /// The `search` operations.
    pub fn search(&self) -> Search<'_> {
        Search(Resource { client: self })
    }
    /// The `settings_certificates` operations.
    pub fn settings_certificates(&self) -> SettingsCertificates<'_> {
        SettingsCertificates(Resource { client: self })
    }
    /// The `settings_classify` operations.
    pub fn settings_classify(&self) -> SettingsClassify<'_> {
        SettingsClassify(Resource { client: self })
    }
    /// The `settings_data` operations.
    pub fn settings_data(&self) -> SettingsData<'_> {
        SettingsData(Resource { client: self })
    }
    /// The `settings_disclose` operations.
    pub fn settings_disclose(&self) -> SettingsDisclose<'_> {
        SettingsDisclose(Resource { client: self })
    }
    /// The `settings_documents` operations.
    pub fn settings_documents(&self) -> SettingsDocuments<'_> {
        SettingsDocuments(Resource { client: self })
    }
    /// The `settings_general` operations.
    pub fn settings_general(&self) -> SettingsGeneral<'_> {
        SettingsGeneral(Resource { client: self })
    }
    /// The `settings_marking` operations.
    pub fn settings_marking(&self) -> SettingsMarking<'_> {
        SettingsMarking(Resource { client: self })
    }
    /// The `settings_notifications` operations.
    pub fn settings_notifications(&self) -> SettingsNotifications<'_> {
        SettingsNotifications(Resource { client: self })
    }
    /// The `settings_security` operations.
    pub fn settings_security(&self) -> SettingsSecurity<'_> {
        SettingsSecurity(Resource { client: self })
    }
    /// The `settings_uses` operations.
    pub fn settings_uses(&self) -> SettingsUses<'_> {
        SettingsUses(Resource { client: self })
    }
    /// The `settings_verify_pages` operations.
    pub fn settings_verify_pages(&self) -> SettingsVerifyPages<'_> {
        SettingsVerifyPages(Resource { client: self })
    }
    /// The `setup` operations.
    pub fn setup(&self) -> Setup<'_> {
        Setup(Resource { client: self })
    }
    /// The `setup_steps` operations.
    pub fn setup_steps(&self) -> SetupSteps<'_> {
        SetupSteps(Resource { client: self })
    }
    /// The `shared_results` operations.
    pub fn shared_results(&self) -> SharedResults<'_> {
        SharedResults(Resource { client: self })
    }
    /// The `signatures` operations.
    pub fn signatures(&self) -> Signatures<'_> {
        Signatures(Resource { client: self })
    }
    /// The `signed_documents` operations.
    pub fn signed_documents(&self) -> SignedDocuments<'_> {
        SignedDocuments(Resource { client: self })
    }
    /// The `signing_log` operations.
    pub fn signing_log(&self) -> SigningLog<'_> {
        SigningLog(Resource { client: self })
    }
    /// The `signups` operations.
    pub fn signups(&self) -> Signups<'_> {
        Signups(Resource { client: self })
    }
    /// The `sso` operations.
    pub fn sso(&self) -> Sso<'_> {
        Sso(Resource { client: self })
    }
    /// The `sso_sign_ins` operations.
    pub fn sso_sign_ins(&self) -> SsoSignIns<'_> {
        SsoSignIns(Resource { client: self })
    }
    /// The `support_tickets` operations.
    pub fn support_tickets(&self) -> SupportTickets<'_> {
        SupportTickets(Resource { client: self })
    }
    /// The `systems` operations.
    pub fn systems(&self) -> Systems<'_> {
        Systems(Resource { client: self })
    }
    /// The `test_runs` operations.
    pub fn test_runs(&self) -> TestRuns<'_> {
        TestRuns(Resource { client: self })
    }
    /// The `test_triggers` operations.
    pub fn test_triggers(&self) -> TestTriggers<'_> {
        TestTriggers(Resource { client: self })
    }
    /// The `timestamp_authority` operations.
    pub fn timestamp_authority(&self) -> TimestampAuthority<'_> {
        TimestampAuthority(Resource { client: self })
    }
    /// The `timestamps` operations.
    pub fn timestamps(&self) -> Timestamps<'_> {
        Timestamps(Resource { client: self })
    }
    /// The `trust_page` operations.
    pub fn trust_page(&self) -> TrustPage<'_> {
        TrustPage(Resource { client: self })
    }
    /// The `trust_pages` operations.
    pub fn trust_pages(&self) -> TrustPages<'_> {
        TrustPages(Resource { client: self })
    }
    /// The `tsa_certificates` operations.
    pub fn tsa_certificates(&self) -> TsaCertificates<'_> {
        TsaCertificates(Resource { client: self })
    }
    /// The `tsa_credentials` operations.
    pub fn tsa_credentials(&self) -> TsaCredentials<'_> {
        TsaCredentials(Resource { client: self })
    }
    /// The `upgrade_requests` operations.
    pub fn upgrade_requests(&self) -> UpgradeRequests<'_> {
        UpgradeRequests(Resource { client: self })
    }
    /// The `uploads` operations.
    pub fn uploads(&self) -> Uploads<'_> {
        Uploads(Resource { client: self })
    }
    /// The `usage` operations.
    pub fn usage(&self) -> Usage<'_> {
        Usage(Resource { client: self })
    }
    /// The `verifications` operations.
    pub fn verifications(&self) -> Verifications<'_> {
        Verifications(Resource { client: self })
    }
    /// The `verify_page_feedback` operations.
    pub fn verify_page_feedback(&self) -> VerifyPageFeedback<'_> {
        VerifyPageFeedback(Resource { client: self })
    }
    /// The `verify_pages` operations.
    pub fn verify_pages(&self) -> VerifyPages<'_> {
        VerifyPages(Resource { client: self })
    }
    /// The `watermark_keys` operations.
    pub fn watermark_keys(&self) -> WatermarkKeys<'_> {
        WatermarkKeys(Resource { client: self })
    }
    /// The `webhook_deliveries` operations.
    pub fn webhook_deliveries(&self) -> WebhookDeliveries<'_> {
        WebhookDeliveries(Resource { client: self })
    }
    /// The `webhook_inbox` operations.
    pub fn webhook_inbox(&self) -> WebhookInbox<'_> {
        WebhookInbox(Resource { client: self })
    }
    /// The `webhooks` operations.
    pub fn webhooks(&self) -> Webhooks<'_> {
        Webhooks(Resource { client: self })
    }
    /// The `workspace` operations.
    pub fn workspace(&self) -> Workspace<'_> {
        Workspace(Resource { client: self })
    }
    /// The `workspace_members` operations.
    pub fn workspace_members(&self) -> WorkspaceMembers<'_> {
        WorkspaceMembers(Resource { client: self })
    }
}
