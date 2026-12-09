//! Generated from https://api.widar.com/openapi.json. Do not edit.

use serde_json::Value;
use widar::{Answer, CallOptions, Client, Error};

pub async fn dispatch(
    c: &Client,
    op: &str,
    p: &[String],
    params: Option<Value>,
    o: CallOptions,
) -> Option<Result<Answer, Error>> {
    match op {
        "access_requests.create" if p.is_empty() => {
            Some(c.access_requests().create(params, o).await)
        }
        "access_requests.deny" if p.len() == 1 => {
            Some(c.access_requests().deny(&p[0], params, o).await)
        }
        "access_requests.get" if p.len() == 1 => {
            Some(c.access_requests().get(&p[0], params, o).await)
        }
        "access_requests.grant" if p.len() == 1 => {
            Some(c.access_requests().grant(&p[0], params, o).await)
        }
        "access_requests.list" if p.is_empty() => Some(c.access_requests().list(params, o).await),
        "access_requests.request" if p.len() == 1 => {
            Some(c.access_requests().request(&p[0], params, o).await)
        }
        "access_requests.revoke" if p.len() == 1 => {
            Some(c.access_requests().revoke(&p[0], params, o).await)
        }
        "accreditations.apply" if p.is_empty() => Some(c.accreditations().apply(params, o).await),
        "accreditations.get" if p.len() == 1 => {
            Some(c.accreditations().get(&p[0], params, o).await)
        }
        "accreditations.list" if p.is_empty() => Some(c.accreditations().list(params, o).await),
        "accreditations.renew" if p.len() == 1 => {
            Some(c.accreditations().renew(&p[0], params, o).await)
        }
        "accreditations.reply" if p.len() == 1 => {
            Some(c.accreditations().reply(&p[0], params, o).await)
        }
        "accreditations.usage" if p.is_empty() => Some(c.accreditations().usage(params, o).await),
        "addons.list" if p.is_empty() => Some(c.addons().list(params, o).await),
        "agent_payments.create" if p.is_empty() => Some(c.agent_payments().create(params, o).await),
        "agent_payments.get" if p.len() == 1 => {
            Some(c.agent_payments().get(&p[0], params, o).await)
        }
        "agent_payments.list" if p.is_empty() => Some(c.agent_payments().list(params, o).await),
        "agent_prompts.get" if p.len() == 1 => Some(c.agent_prompts().get(&p[0], params, o).await),
        "agent_prompts.list" if p.is_empty() => Some(c.agent_prompts().list(params, o).await),
        "alert_rules.create" if p.is_empty() => Some(c.alert_rules().create(params, o).await),
        "alert_rules.delete" if p.len() == 1 => {
            Some(c.alert_rules().delete(&p[0], params, o).await)
        }
        "alert_rules.list" if p.is_empty() => Some(c.alert_rules().list(params, o).await),
        "alert_rules.preview" if p.len() == 1 => {
            Some(c.alert_rules().preview(&p[0], params, o).await)
        }
        "alert_rules.update" if p.len() == 1 => {
            Some(c.alert_rules().update(&p[0], params, o).await)
        }
        "api_logs.get" if p.len() == 1 => Some(c.api_logs().get(&p[0], params, o).await),
        "api_logs.list" if p.is_empty() => Some(c.api_logs().list(params, o).await),
        "assistant_actions.confirm" if p.len() == 1 => {
            Some(c.assistant_actions().confirm(&p[0], params, o).await)
        }
        "assistant_actions.reject" if p.len() == 1 => {
            Some(c.assistant_actions().reject(&p[0], params, o).await)
        }
        "attestation_measurements.create" if p.len() == 1 => {
            Some(c.attestation_measurements().create(&p[0], params, o).await)
        }
        "attestation_measurements.delete" if p.len() == 2 => Some(
            c.attestation_measurements()
                .delete(&p[0], &p[1], params, o)
                .await,
        ),
        "attestation_measurements.list" if p.len() == 1 => {
            Some(c.attestation_measurements().list(&p[0], params, o).await)
        }
        "attestations.create" if p.is_empty() => Some(c.attestations().create(params, o).await),
        "badge.get" if p.is_empty() => Some(c.badge().get(params, o).await),
        "badge.status" if p.len() == 1 => Some(c.badge().status(&p[0], params, o).await),
        "badge.update" if p.is_empty() => Some(c.badge().update(params, o).await),
        "billing.get" if p.is_empty() => Some(c.billing().get(params, o).await),
        "billing_activity.list" if p.is_empty() => Some(c.billing_activity().list(params, o).await),
        "certificate_log.consistency_proof" if p.is_empty() => {
            Some(c.certificate_log().consistency_proof(params, o).await)
        }
        "certificate_log.get" if p.len() == 1 => {
            Some(c.certificate_log().get(&p[0], params, o).await)
        }
        "certificate_log.head" if p.is_empty() => Some(c.certificate_log().head(params, o).await),
        "certificate_log.inclusion_proof" if p.is_empty() => {
            Some(c.certificate_log().inclusion_proof(params, o).await)
        }
        "certificate_log.list" if p.is_empty() => Some(c.certificate_log().list(params, o).await),
        "certificates.attestation_nonce" if p.is_empty() => {
            Some(c.certificates().attestation_nonce(params, o).await)
        }
        "certificates.create" if p.is_empty() => Some(c.certificates().create(params, o).await),
        "certificates.download" if p.len() == 1 => {
            Some(c.certificates().download(&p[0], params, o).await)
        }
        "certificates.get" if p.len() == 1 => Some(c.certificates().get(&p[0], params, o).await),
        "certificates.list" if p.is_empty() => Some(c.certificates().list(params, o).await),
        "certificates.renew" if p.len() == 1 => {
            Some(c.certificates().renew(&p[0], params, o).await)
        }
        "certificates.revoke" if p.len() == 1 => {
            Some(c.certificates().revoke(&p[0], params, o).await)
        }
        "checkout_sessions.create" if p.is_empty() => {
            Some(c.checkout_sessions().create(params, o).await)
        }
        "classifications.create" if p.is_empty() => {
            Some(c.classifications().create(params, o).await)
        }
        "compliance.export" if p.is_empty() => Some(c.compliance().export(params, o).await),
        "compliance.get" if p.is_empty() => Some(c.compliance().get(params, o).await),
        "compliance_alerts.acknowledge" if p.len() == 1 => {
            Some(c.compliance_alerts().acknowledge(&p[0], params, o).await)
        }
        "compliance_alerts.list" if p.is_empty() => {
            Some(c.compliance_alerts().list(params, o).await)
        }
        "compliance_checks.get" if p.len() == 1 => {
            Some(c.compliance_checks().get(&p[0], params, o).await)
        }
        "compliance_checks.list" if p.is_empty() => {
            Some(c.compliance_checks().list(params, o).await)
        }
        "compliance_checks.run" if p.len() == 1 => {
            Some(c.compliance_checks().run(&p[0], params, o).await)
        }
        "compliance_checks.update" if p.len() == 1 => {
            Some(c.compliance_checks().update(&p[0], params, o).await)
        }
        "compliance_packs.list" if p.is_empty() => Some(c.compliance_packs().list(params, o).await),
        "compliance_packs.update" if p.len() == 1 => {
            Some(c.compliance_packs().update(&p[0], params, o).await)
        }
        "compliance_tasks.close" if p.len() == 1 => {
            Some(c.compliance_tasks().close(&p[0], params, o).await)
        }
        "compliance_tasks.list" if p.is_empty() => Some(c.compliance_tasks().list(params, o).await),
        "compliance_tasks.update" if p.len() == 1 => {
            Some(c.compliance_tasks().update(&p[0], params, o).await)
        }
        "connections.disconnect" if p.len() == 1 => {
            Some(c.connections().disconnect(&p[0], params, o).await)
        }
        "connections.list" if p.is_empty() => Some(c.connections().list(params, o).await),
        "conversations.ask" if p.is_empty() => Some(c.conversations().ask(params, o).await),
        "conversations.delete" if p.len() == 1 => {
            Some(c.conversations().delete(&p[0], params, o).await)
        }
        "conversations.get" if p.len() == 1 => Some(c.conversations().get(&p[0], params, o).await),
        "conversations.list" if p.is_empty() => Some(c.conversations().list(params, o).await),
        "conversations.save" if p.len() == 1 => {
            Some(c.conversations().save(&p[0], params, o).await)
        }
        "credit.buy" if p.is_empty() => Some(c.credit().buy(params, o).await),
        "detection_membership.get" if p.is_empty() => {
            Some(c.detection_membership().get(params, o).await)
        }
        "detection_membership.join" if p.is_empty() => {
            Some(c.detection_membership().join(params, o).await)
        }
        "detection_membership.leave" if p.is_empty() => {
            Some(c.detection_membership().leave(params, o).await)
        }
        "detection_membership.update" if p.is_empty() => {
            Some(c.detection_membership().update(params, o).await)
        }
        "detection_settings.get" if p.is_empty() => {
            Some(c.detection_settings().get(params, o).await)
        }
        "disclosure_kits.assets" if p.len() == 1 => {
            Some(c.disclosure_kits().assets(&p[0], params, o).await)
        }
        "disclosure_kits.get" if p.len() == 1 => {
            Some(c.disclosure_kits().get(&p[0], params, o).await)
        }
        "disclosure_kits.update" if p.len() == 1 => {
            Some(c.disclosure_kits().update(&p[0], params, o).await)
        }
        "disclosure_labels.list" if p.is_empty() => {
            Some(c.disclosure_labels().list(params, o).await)
        }
        "domains.create" if p.is_empty() => Some(c.domains().create(params, o).await),
        "domains.delete" if p.len() == 1 => Some(c.domains().delete(&p[0], params, o).await),
        "domains.get" if p.len() == 1 => Some(c.domains().get(&p[0], params, o).await),
        "domains.list" if p.is_empty() => Some(c.domains().list(params, o).await),
        "domains.validate" if p.len() == 1 => Some(c.domains().validate(&p[0], params, o).await),
        "downloads.list" if p.is_empty() => Some(c.downloads().list(params, o).await),
        "enrolment_tokens.create" if p.len() == 1 => {
            Some(c.enrolment_tokens().create(&p[0], params, o).await)
        }
        "enrolment_tokens.list" if p.is_empty() => Some(c.enrolment_tokens().list(params, o).await),
        "enrolment_tokens.revoke" if p.len() == 1 => {
            Some(c.enrolment_tokens().revoke(&p[0], params, o).await)
        }
        "event_types.list" if p.is_empty() => Some(c.event_types().list(params, o).await),
        "events.get" if p.len() == 1 => Some(c.events().get(&p[0], params, o).await),
        "events.list" if p.is_empty() => Some(c.events().list(params, o).await),
        "events.stream" if p.is_empty() => Some(c.events().stream(params, o).await),
        "evidence_packs.compare" if p.len() == 1 => {
            Some(c.evidence_packs().compare(&p[0], params, o).await)
        }
        "evidence_packs.compare_versions" if p.len() == 1 => {
            Some(c.evidence_packs().compare_versions(&p[0], params, o).await)
        }
        "evidence_packs.download" if p.len() == 1 => {
            Some(c.evidence_packs().download(&p[0], params, o).await)
        }
        "evidence_packs.generate" if p.len() == 1 => {
            Some(c.evidence_packs().generate(&p[0], params, o).await)
        }
        "evidence_packs.get" if p.len() == 1 => {
            Some(c.evidence_packs().get(&p[0], params, o).await)
        }
        "evidence_packs.list" if p.is_empty() => Some(c.evidence_packs().list(params, o).await),
        "evidence_packs.list_versions" if p.len() == 1 => {
            Some(c.evidence_packs().list_versions(&p[0], params, o).await)
        }
        "evidence_packs.share" if p.len() == 1 => {
            Some(c.evidence_packs().share(&p[0], params, o).await)
        }
        "evidence_record.download" if p.len() == 1 => {
            Some(c.evidence_record().download(&p[0], params, o).await)
        }
        "evidence_record.get" if p.len() == 1 => {
            Some(c.evidence_record().get(&p[0], params, o).await)
        }
        "evidence_record.share" if p.len() == 1 => {
            Some(c.evidence_record().share(&p[0], params, o).await)
        }
        "evidence_shares.list" if p.len() == 1 => {
            Some(c.evidence_shares().list(&p[0], params, o).await)
        }
        "evidence_shares.open" if p.len() == 1 => {
            Some(c.evidence_shares().open(&p[0], params, o).await)
        }
        "evidence_shares.revoke" if p.len() == 2 => {
            Some(c.evidence_shares().revoke(&p[0], &p[1], params, o).await)
        }
        "evidence_shares.view" if p.len() == 1 => {
            Some(c.evidence_shares().view(&p[0], params, o).await)
        }
        "external_schemes.list" if p.is_empty() => Some(c.external_schemes().list(params, o).await),
        "external_schemes.list_public" if p.is_empty() => {
            Some(c.external_schemes().list_public(params, o).await)
        }
        "held_items.list" if p.is_empty() => Some(c.held_items().list(params, o).await),
        "hosted_manifests.get" if p.len() == 1 => {
            Some(c.hosted_manifests().get(&p[0], params, o).await)
        }
        "install_manifests.create" if p.len() == 1 => {
            Some(c.install_manifests().create(&p[0], params, o).await)
        }
        "install_signatures.create" if p.len() == 1 => {
            Some(c.install_signatures().create(&p[0], params, o).await)
        }
        "installs.enrol" if p.is_empty() => Some(c.installs().enrol(params, o).await),
        "installs.get" if p.len() == 1 => Some(c.installs().get(&p[0], params, o).await),
        "installs.keys" if p.len() == 1 => Some(c.installs().keys(&p[0], params, o).await),
        "installs.list" if p.is_empty() => Some(c.installs().list(params, o).await),
        "installs.records" if p.len() == 1 => Some(c.installs().records(&p[0], params, o).await),
        "installs.register" if p.is_empty() => Some(c.installs().register(params, o).await),
        "installs.report" if p.len() == 1 => Some(c.installs().report(&p[0], params, o).await),
        "interop_verifications.create" if p.is_empty() => {
            Some(c.interop_verifications().create(params, o).await)
        }
        "invites.list" if p.is_empty() => Some(c.invites().list(params, o).await),
        "key_check.get" if p.is_empty() => Some(c.key_check().get(params, o).await),
        "keys.create" if p.is_empty() => Some(c.keys().create(params, o).await),
        "keys.list" if p.is_empty() => Some(c.keys().list(params, o).await),
        "keys.revoke" if p.len() == 1 => Some(c.keys().revoke(&p[0], params, o).await),
        "keys.roll" if p.len() == 1 => Some(c.keys().roll(&p[0], params, o).await),
        "keys.update" if p.len() == 1 => Some(c.keys().update(&p[0], params, o).await),
        "legal_entity.get" if p.is_empty() => Some(c.legal_entity().get(params, o).await),
        "legal_entity.submit" if p.is_empty() => Some(c.legal_entity().submit(params, o).await),
        "legal_entity.update" if p.is_empty() => Some(c.legal_entity().update(params, o).await),
        "legal_entity.withdraw" if p.is_empty() => Some(c.legal_entity().withdraw(params, o).await),
        "legal_entity_messages.reply" if p.is_empty() => {
            Some(c.legal_entity_messages().reply(params, o).await)
        }
        "licensees.create" if p.len() == 1 => Some(c.licensees().create(&p[0], params, o).await),
        "licensees.list" if p.len() == 1 => Some(c.licensees().list(&p[0], params, o).await),
        "manifests.create" if p.is_empty() => Some(c.manifests().create(params, o).await),
        "manifests.download" if p.len() == 1 => {
            Some(c.manifests().download(&p[0], params, o).await)
        }
        "manifests.get" if p.len() == 1 => Some(c.manifests().get(&p[0], params, o).await),
        "mark_records.get" if p.len() == 1 => Some(c.mark_records().get(&p[0], params, o).await),
        "mark_records.list" if p.is_empty() => Some(c.mark_records().list(params, o).await),
        "marking.export" if p.is_empty() => Some(c.marking().export(params, o).await),
        "marking_batches.create" if p.is_empty() => {
            Some(c.marking_batches().create(params, o).await)
        }
        "marking_batches.download" if p.len() == 1 => {
            Some(c.marking_batches().download(&p[0], params, o).await)
        }
        "marking_batches.get" if p.len() == 1 => {
            Some(c.marking_batches().get(&p[0], params, o).await)
        }
        "marking_batches.list" if p.is_empty() => Some(c.marking_batches().list(params, o).await),
        "marking_failures.get" if p.len() == 1 => {
            Some(c.marking_failures().get(&p[0], params, o).await)
        }
        "marking_failures.list" if p.is_empty() => Some(c.marking_failures().list(params, o).await),
        "marking_failures.resolve" if p.len() == 1 => {
            Some(c.marking_failures().resolve(&p[0], params, o).await)
        }
        "marking_stats.get" if p.is_empty() => Some(c.marking_stats().get(params, o).await),
        "markings.create" if p.is_empty() => Some(c.markings().create(params, o).await),
        "mcp_server.get" if p.is_empty() => Some(c.mcp_server().get(params, o).await),
        "member_listing.get" if p.is_empty() => Some(c.member_listing().get(params, o).await),
        "member_listing.publish" if p.is_empty() => {
            Some(c.member_listing().publish(params, o).await)
        }
        "member_listing.submit" if p.is_empty() => Some(c.member_listing().submit(params, o).await),
        "member_listing.unpublish" if p.is_empty() => {
            Some(c.member_listing().unpublish(params, o).await)
        }
        "member_listing.update" if p.is_empty() => Some(c.member_listing().update(params, o).await),
        "member_listing.withdraw" if p.is_empty() => {
            Some(c.member_listing().withdraw(params, o).await)
        }
        "member_sign_ins.list" if p.is_empty() => Some(c.member_sign_ins().list(params, o).await),
        "members.get" if p.len() == 1 => Some(c.members().get(&p[0], params, o).await),
        "members.list" if p.is_empty() => Some(c.members().list(params, o).await),
        "overview.get" if p.is_empty() => Some(c.overview().get(params, o).await),
        "partner_brand.get" if p.is_empty() => Some(c.partner_brand().get(params, o).await),
        "partner_brand.update" if p.is_empty() => Some(c.partner_brand().update(params, o).await),
        "partner_revenue_share.get" if p.is_empty() => {
            Some(c.partner_revenue_share().get(params, o).await)
        }
        "partner_revenue_share.statement" if p.len() == 1 => {
            Some(c.partner_revenue_share().statement(&p[0], params, o).await)
        }
        "partner_workspaces.create" if p.is_empty() => {
            Some(c.partner_workspaces().create(params, o).await)
        }
        "partner_workspaces.get" if p.len() == 1 => {
            Some(c.partner_workspaces().get(&p[0], params, o).await)
        }
        "partner_workspaces.list" if p.is_empty() => {
            Some(c.partner_workspaces().list(params, o).await)
        }
        "partner_workspaces.resume" if p.len() == 1 => {
            Some(c.partner_workspaces().resume(&p[0], params, o).await)
        }
        "partner_workspaces.suspend" if p.len() == 1 => {
            Some(c.partner_workspaces().suspend(&p[0], params, o).await)
        }
        "plan.change" if p.is_empty() => Some(c.plan().change(params, o).await),
        "plan.preview" if p.is_empty() => Some(c.plan().preview(params, o).await),
        "plans.list" if p.is_empty() => Some(c.plans().list(params, o).await),
        "plugin_keys.create" if p.is_empty() => Some(c.plugin_keys().create(params, o).await),
        "plugin_keys.list" if p.is_empty() => Some(c.plugin_keys().list(params, o).await),
        "plugin_keys.revoke" if p.len() == 1 => {
            Some(c.plugin_keys().revoke(&p[0], params, o).await)
        }
        "plugin_keys.roll" if p.len() == 1 => Some(c.plugin_keys().roll(&p[0], params, o).await),
        "policies.compare" if p.len() == 1 => Some(c.policies().compare(&p[0], params, o).await),
        "policies.create" if p.len() == 1 => Some(c.policies().create(&p[0], params, o).await),
        "policies.discard" if p.len() == 1 => Some(c.policies().discard(&p[0], params, o).await),
        "policies.get" if p.len() == 1 => Some(c.policies().get(&p[0], params, o).await),
        "policies.list" if p.len() == 1 => Some(c.policies().list(&p[0], params, o).await),
        "policies.publish" if p.len() == 1 => Some(c.policies().publish(&p[0], params, o).await),
        "policies.update" if p.len() == 1 => Some(c.policies().update(&p[0], params, o).await),
        "public_verifications.create" if p.is_empty() => {
            Some(c.public_verifications().create(params, o).await)
        }
        "public_verifications.feedback" if p.len() == 1 => {
            Some(c.public_verifications().feedback(&p[0], params, o).await)
        }
        "public_verifications.result" if p.len() == 1 => {
            Some(c.public_verifications().result(&p[0], params, o).await)
        }
        "public_verify_pages.get" if p.len() == 1 => {
            Some(c.public_verify_pages().get(&p[0], params, o).await)
        }
        "realtime.create_token" if p.is_empty() => Some(c.realtime().create_token(params, o).await),
        "receipts.download" if p.len() == 1 => Some(c.receipts().download(&p[0], params, o).await),
        "receipts.get" if p.len() == 1 => Some(c.receipts().get(&p[0], params, o).await),
        "receipts.list" if p.is_empty() => Some(c.receipts().list(params, o).await),
        "recover.algorithms" if p.is_empty() => Some(c.recover().algorithms(params, o).await),
        "recover.by_binding" if p.is_empty() => Some(c.recover().by_binding(params, o).await),
        "recover.by_binding_query" if p.is_empty() => {
            Some(c.recover().by_binding_query(params, o).await)
        }
        "recover.by_content" if p.is_empty() => Some(c.recover().by_content(params, o).await),
        "recover.manifest" if p.len() == 1 => Some(c.recover().manifest(&p[0], params, o).await),
        "renewal_agents.list" if p.is_empty() => Some(c.renewal_agents().list(params, o).await),
        "route_reports.create" if p.len() == 1 => {
            Some(c.route_reports().create(&p[0], params, o).await)
        }
        "routes.capability_record" if p.len() == 1 => {
            Some(c.routes().capability_record(&p[0], params, o).await)
        }
        "routes.create" if p.is_empty() => Some(c.routes().create(params, o).await),
        "routes.delete" if p.len() == 1 => Some(c.routes().delete(&p[0], params, o).await),
        "routes.eligible" if p.is_empty() => Some(c.routes().eligible(params, o).await),
        "routes.export" if p.is_empty() => Some(c.routes().export(params, o).await),
        "routes.get" if p.len() == 1 => Some(c.routes().get(&p[0], params, o).await),
        "routes.import" if p.is_empty() => Some(c.routes().import(params, o).await),
        "routes.list" if p.is_empty() => Some(c.routes().list(params, o).await),
        "routes.update" if p.len() == 1 => Some(c.routes().update(&p[0], params, o).await),
        "routes.verify" if p.len() == 1 => Some(c.routes().verify(&p[0], params, o).await),
        "sales_meetings.list" if p.is_empty() => Some(c.sales_meetings().list(params, o).await),
        "sales_meetings.slots" if p.is_empty() => Some(c.sales_meetings().slots(params, o).await),
        "search.query" if p.is_empty() => Some(c.search().query(params, o).await),
        "settings_certificates.get" if p.is_empty() => {
            Some(c.settings_certificates().get(params, o).await)
        }
        "settings_certificates.update" if p.is_empty() => {
            Some(c.settings_certificates().update(params, o).await)
        }
        "settings_classify.get" if p.is_empty() => Some(c.settings_classify().get(params, o).await),
        "settings_classify.update" if p.is_empty() => {
            Some(c.settings_classify().update(params, o).await)
        }
        "settings_data.get" if p.is_empty() => Some(c.settings_data().get(params, o).await),
        "settings_disclose.get" if p.is_empty() => Some(c.settings_disclose().get(params, o).await),
        "settings_disclose.update" if p.is_empty() => {
            Some(c.settings_disclose().update(params, o).await)
        }
        "settings_documents.get" if p.is_empty() => {
            Some(c.settings_documents().get(params, o).await)
        }
        "settings_documents.update" if p.is_empty() => {
            Some(c.settings_documents().update(params, o).await)
        }
        "settings_general.get" if p.is_empty() => Some(c.settings_general().get(params, o).await),
        "settings_marking.get" if p.is_empty() => Some(c.settings_marking().get(params, o).await),
        "settings_marking.update" if p.is_empty() => {
            Some(c.settings_marking().update(params, o).await)
        }
        "settings_notifications.get" if p.is_empty() => {
            Some(c.settings_notifications().get(params, o).await)
        }
        "settings_notifications.update" if p.is_empty() => {
            Some(c.settings_notifications().update(params, o).await)
        }
        "settings_security.get" if p.is_empty() => Some(c.settings_security().get(params, o).await),
        "settings_security.test" if p.is_empty() => {
            Some(c.settings_security().test(params, o).await)
        }
        "settings_security.update" if p.is_empty() => {
            Some(c.settings_security().update(params, o).await)
        }
        "settings_uses.get" if p.is_empty() => Some(c.settings_uses().get(params, o).await),
        "settings_uses.update" if p.is_empty() => Some(c.settings_uses().update(params, o).await),
        "settings_verify_pages.get" if p.is_empty() => {
            Some(c.settings_verify_pages().get(params, o).await)
        }
        "settings_verify_pages.update" if p.is_empty() => {
            Some(c.settings_verify_pages().update(params, o).await)
        }
        "setup.update" if p.is_empty() => Some(c.setup().update(params, o).await),
        "setup_steps.dismiss" if p.len() == 1 => {
            Some(c.setup_steps().dismiss(&p[0], params, o).await)
        }
        "setup_steps.restore" if p.len() == 1 => {
            Some(c.setup_steps().restore(&p[0], params, o).await)
        }
        "shared_results.get" if p.len() == 1 => {
            Some(c.shared_results().get(&p[0], params, o).await)
        }
        "signatures.create" if p.is_empty() => Some(c.signatures().create(params, o).await),
        "signed_documents.get" if p.len() == 1 => {
            Some(c.signed_documents().get(&p[0], params, o).await)
        }
        "signing_log.export" if p.is_empty() => Some(c.signing_log().export(params, o).await),
        "signing_log.list" if p.is_empty() => Some(c.signing_log().list(params, o).await),
        "signups.create" if p.is_empty() => Some(c.signups().create(params, o).await),
        "signups.verify" if p.len() == 1 => Some(c.signups().verify(&p[0], params, o).await),
        "sso.discover" if p.is_empty() => Some(c.sso().discover(params, o).await),
        "sso.start" if p.is_empty() => Some(c.sso().start(params, o).await),
        "sso_sign_ins.list" if p.is_empty() => Some(c.sso_sign_ins().list(params, o).await),
        "support_tickets.create" if p.is_empty() => {
            Some(c.support_tickets().create(params, o).await)
        }
        "support_tickets.list" if p.is_empty() => Some(c.support_tickets().list(params, o).await),
        "systems.create" if p.is_empty() => Some(c.systems().create(params, o).await),
        "systems.get" if p.len() == 1 => Some(c.systems().get(&p[0], params, o).await),
        "systems.list" if p.is_empty() => Some(c.systems().list(params, o).await),
        "systems.retire" if p.len() == 1 => Some(c.systems().retire(&p[0], params, o).await),
        "systems.submit_validation" if p.len() == 1 => {
            Some(c.systems().submit_validation(&p[0], params, o).await)
        }
        "systems.update" if p.len() == 1 => Some(c.systems().update(&p[0], params, o).await),
        "test_runs.create" if p.len() == 1 => Some(c.test_runs().create(&p[0], params, o).await),
        "test_runs.get" if p.len() == 1 => Some(c.test_runs().get(&p[0], params, o).await),
        "test_runs.list" if p.len() == 1 => Some(c.test_runs().list(&p[0], params, o).await),
        "test_triggers.create" if p.is_empty() => Some(c.test_triggers().create(params, o).await),
        "timestamp_authority.get" if p.is_empty() => {
            Some(c.timestamp_authority().get(params, o).await)
        }
        "timestamps.create" if p.is_empty() => Some(c.timestamps().create(params, o).await),
        "timestamps.get" if p.len() == 1 => Some(c.timestamps().get(&p[0], params, o).await),
        "timestamps.list" if p.is_empty() => Some(c.timestamps().list(params, o).await),
        "timestamps.token" if p.len() == 1 => Some(c.timestamps().token(&p[0], params, o).await),
        "timestamps.verify" if p.is_empty() => Some(c.timestamps().verify(params, o).await),
        "trust_page.get" if p.is_empty() => Some(c.trust_page().get(params, o).await),
        "trust_page.publish" if p.is_empty() => Some(c.trust_page().publish(params, o).await),
        "trust_page.unpublish" if p.is_empty() => Some(c.trust_page().unpublish(params, o).await),
        "trust_page.update" if p.is_empty() => Some(c.trust_page().update(params, o).await),
        "trust_pages.get" if p.len() == 1 => Some(c.trust_pages().get(&p[0], params, o).await),
        "tsa_certificates.list" if p.is_empty() => Some(c.tsa_certificates().list(params, o).await),
        "tsa_credentials.create" if p.is_empty() => {
            Some(c.tsa_credentials().create(params, o).await)
        }
        "tsa_credentials.list" if p.is_empty() => Some(c.tsa_credentials().list(params, o).await),
        "tsa_credentials.revoke" if p.len() == 1 => {
            Some(c.tsa_credentials().revoke(&p[0], params, o).await)
        }
        "upgrade_requests.list" if p.is_empty() => Some(c.upgrade_requests().list(params, o).await),
        "uploads.create" if p.is_empty() => Some(c.uploads().create(params, o).await),
        "uploads.get" if p.len() == 1 => Some(c.uploads().get(&p[0], params, o).await),
        "usage.get" if p.is_empty() => Some(c.usage().get(params, o).await),
        "verifications.create" if p.is_empty() => Some(c.verifications().create(params, o).await),
        "verifications.export" if p.is_empty() => Some(c.verifications().export(params, o).await),
        "verifications.get" if p.len() == 1 => Some(c.verifications().get(&p[0], params, o).await),
        "verifications.list" if p.is_empty() => Some(c.verifications().list(params, o).await),
        "verifications.result" if p.len() == 1 => {
            Some(c.verifications().result(&p[0], params, o).await)
        }
        "verifications.share" if p.len() == 1 => {
            Some(c.verifications().share(&p[0], params, o).await)
        }
        "verifications.unshare" if p.len() == 1 => {
            Some(c.verifications().unshare(&p[0], params, o).await)
        }
        "verifications.update" if p.len() == 1 => {
            Some(c.verifications().update(&p[0], params, o).await)
        }
        "verify_page_feedback.list" if p.len() == 1 => {
            Some(c.verify_page_feedback().list(&p[0], params, o).await)
        }
        "verify_page_feedback.review" if p.len() == 2 => Some(
            c.verify_page_feedback()
                .review(&p[0], &p[1], params, o)
                .await,
        ),
        "verify_pages.check" if p.len() == 1 => {
            Some(c.verify_pages().check(&p[0], params, o).await)
        }
        "verify_pages.create" if p.is_empty() => Some(c.verify_pages().create(params, o).await),
        "verify_pages.get" if p.len() == 1 => Some(c.verify_pages().get(&p[0], params, o).await),
        "verify_pages.list" if p.is_empty() => Some(c.verify_pages().list(params, o).await),
        "verify_pages.publish" if p.len() == 1 => {
            Some(c.verify_pages().publish(&p[0], params, o).await)
        }
        "verify_pages.unpublish" if p.len() == 1 => {
            Some(c.verify_pages().unpublish(&p[0], params, o).await)
        }
        "verify_pages.update" if p.len() == 1 => {
            Some(c.verify_pages().update(&p[0], params, o).await)
        }
        "watermark_keys.get" if p.len() == 1 => {
            Some(c.watermark_keys().get(&p[0], params, o).await)
        }
        "watermark_keys.import" if p.is_empty() => Some(c.watermark_keys().import(params, o).await),
        "watermark_keys.import_registered" if p.len() == 1 => {
            Some(c.watermark_keys().import_registered(&p[0], params, o).await)
        }
        "watermark_keys.list" if p.len() == 1 => {
            Some(c.watermark_keys().list(&p[0], params, o).await)
        }
        "watermark_keys.list_imported" if p.is_empty() => {
            Some(c.watermark_keys().list_imported(params, o).await)
        }
        "watermark_keys.register" if p.is_empty() => {
            Some(c.watermark_keys().register(params, o).await)
        }
        "watermark_keys.reply" if p.len() == 1 => {
            Some(c.watermark_keys().reply(&p[0], params, o).await)
        }
        "watermark_keys.rotate" if p.len() == 1 => {
            Some(c.watermark_keys().rotate(&p[0], params, o).await)
        }
        "watermark_keys.send_material" if p.len() == 1 => {
            Some(c.watermark_keys().send_material(&p[0], params, o).await)
        }
        "watermark_keys.withdraw" if p.len() == 1 => {
            Some(c.watermark_keys().withdraw(&p[0], params, o).await)
        }
        "webhook_deliveries.get" if p.len() == 1 => {
            Some(c.webhook_deliveries().get(&p[0], params, o).await)
        }
        "webhook_deliveries.list" if p.is_empty() => {
            Some(c.webhook_deliveries().list(params, o).await)
        }
        "webhook_deliveries.resend" if p.len() == 1 => {
            Some(c.webhook_deliveries().resend(&p[0], params, o).await)
        }
        "webhook_inbox.clear" if p.is_empty() => Some(c.webhook_inbox().clear(params, o).await),
        "webhook_inbox.get" if p.is_empty() => Some(c.webhook_inbox().get(params, o).await),
        "webhooks.create" if p.is_empty() => Some(c.webhooks().create(params, o).await),
        "webhooks.delete" if p.len() == 1 => Some(c.webhooks().delete(&p[0], params, o).await),
        "webhooks.get" if p.len() == 1 => Some(c.webhooks().get(&p[0], params, o).await),
        "webhooks.health" if p.is_empty() => Some(c.webhooks().health(params, o).await),
        "webhooks.list" if p.is_empty() => Some(c.webhooks().list(params, o).await),
        "webhooks.public_key" if p.is_empty() => Some(c.webhooks().public_key(params, o).await),
        "webhooks.recover" if p.len() == 1 => Some(c.webhooks().recover(&p[0], params, o).await),
        "webhooks.roll_secret" if p.len() == 1 => {
            Some(c.webhooks().roll_secret(&p[0], params, o).await)
        }
        "webhooks.test" if p.len() == 1 => Some(c.webhooks().test(&p[0], params, o).await),
        "webhooks.update" if p.len() == 1 => Some(c.webhooks().update(&p[0], params, o).await),
        "workspace.get" if p.is_empty() => Some(c.workspace().get(params, o).await),
        "workspace_members.list" if p.is_empty() => {
            Some(c.workspace_members().list(params, o).await)
        }
        _ => None,
    }
}
