// Why: systemprompt_identifiers::define_id! carries a cfg_attr on feature
// "sqlx" that expands in this crate, which has no database and never derives
// sqlx::Type, so the value is declared to keep unexpected_cfgs quiet.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(feature, values(\"sqlx\"))");
}
