//! Alias resolution (MAIL-M33): the COALESCE-unique semantics — a NULL domain
//! matches ONLY a NULL-domain alias and vice versa; lookup is case-insensitive
//! on the local part.

use backbone_mail::application::service::AliasWriteService;
use uuid::Uuid;

use super::common;

/// A local part no other test (or earlier run) can have used: the lookup is by
/// name, so a fixed name would collide with rows a crashed run left behind.
fn unique_name(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::new_v4().simple())
}

/// Insert a `mail_alias_domains` row — `mail_aliases.alias_domain_id` is a
/// foreign key, so an alias on a domain needs the domain to exist first.
async fn seed_domain(pool: &sqlx::PgPool) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO messaging.mail_alias_domains (id, name) VALUES ($1, $2)")
        .bind(id)
        .bind(format!("{}.example", Uuid::new_v4().simple()))
        .execute(pool)
        .await
        .expect("seed alias domain");
    id
}

async fn seed_alias(pool: &sqlx::PgPool, name: &str, domain: Option<Uuid>) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO messaging.mail_aliases (id, alias_name, alias_domain_id) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(name)
        .bind(domain)
        .execute(pool)
        .await
        .expect("seed alias");
    id
}

#[tokio::test]
async fn resolve_honors_null_domain_semantics() {
    let Some(pool) = common::test_pool().await else {
        common::skipped("alias COALESCE-unique resolution");
        return;
    };
    let svc = AliasWriteService::new(pool.clone());
    let name = unique_name("sales");
    let missing = unique_name("nope");
    let d1 = seed_domain(&pool).await;
    let other = seed_domain(&pool).await;
    let null_id = seed_alias(&pool, &name, None).await;
    let dom_id = seed_alias(&pool, &name, Some(d1)).await;

    // NULL domain resolves against the NULL-domain alias only.
    let got = svc.resolve(&name, None).await.unwrap().expect("null-domain alias");
    assert_eq!(got.id, null_id);
    assert!(got.alias_domain_id.is_none());

    // A concrete domain resolves against the matching domain row only.
    let got = svc.resolve(&name, Some(d1)).await.unwrap().expect("domain alias");
    assert_eq!(got.id, dom_id);

    // A DIFFERENT domain must NOT fall back to the NULL-domain row — that is
    // the whole point of MAIL-M33's COALESCE unique.
    assert!(svc.resolve(&name, Some(other)).await.unwrap().is_none());

    // Unknown local part → None (the caller's bounce/catchall decision).
    assert!(svc.resolve(&missing, None).await.unwrap().is_none());

    sqlx::query("DELETE FROM messaging.mail_aliases WHERE id = ANY($1)")
        .bind(&[null_id, dom_id])
        .execute(&pool)
        .await
        .ok();
    sqlx::query("DELETE FROM messaging.mail_alias_domains WHERE id = ANY($1)")
        .bind(&[d1, other])
        .execute(&pool)
        .await
        .ok();
}

#[tokio::test]
async fn resolve_normalizes_case_and_rejects_empty() {
    let Some(pool) = common::test_pool().await else {
        common::skipped("alias normalization");
        return;
    };
    let svc = AliasWriteService::new(pool.clone());
    let name = unique_name("helpdesk");
    let id = seed_alias(&pool, &name, None).await;

    let got = svc.resolve(&format!("  {} ", name.to_uppercase()), None).await.unwrap().expect("case-insensitive + trimmed");
    assert_eq!(got.id, id);
    assert!(svc.resolve("", None).await.is_err());

    sqlx::query("DELETE FROM messaging.mail_aliases WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .ok();
}
