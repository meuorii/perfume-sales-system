use super::{
    config_files::Files,
    scram,
    target::{self, Target},
};
use crate::{administration, config::verified_options};
use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::{Connection, PgConnection};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    path::Path,
    time::Duration,
};
use zeroize::Zeroizing;

type Result<T> = std::result::Result<T, &'static str>;
type Values = BTreeMap<String, Zeroizing<String>>;
fn get<'a>(values: &'a Values, key: &str) -> Option<&'a str> {
    values
        .get(key)
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty())
}
fn prompt(label: &str) -> Result<String> {
    print!("{label}");
    io::stdout().flush().map_err(|_| "Cannot read input")?;
    let mut value = String::new();
    io::stdin()
        .read_line(&mut value)
        .map_err(|_| "Cannot read input")?;
    Ok(value.trim().to_owned())
}
async fn connect(raw: &str, root: Option<&str>) -> Result<PgConnection> {
    let options = verified_options(raw, root)?;
    tokio::time::timeout(
        Duration::from_secs(20),
        PgConnection::connect_with(&options),
    )
    .await
    .map_err(|_| "Database connection timed out")?
    .map_err(|e| match e {
        sqlx::Error::Tls(_) => "TLS verification failed; check the pooler hostname and trusted CA",
        sqlx::Error::Database(ref db) if db.code().as_deref() == Some("28P01") => {
            "Database authentication failed"
        }
        _ => "Database connection failed; check the Session pooler URL, password and CA",
    })
}
async fn runtime_connect(raw: &str, root: Option<&str>) -> Result<Option<PgConnection>> {
    let options = verified_options(raw, root)?;
    match tokio::time::timeout(
        Duration::from_secs(20),
        PgConnection::connect_with(&options),
    )
    .await
    {
        Ok(Ok(conn)) => Ok(Some(conn)),
        Ok(Err(sqlx::Error::Database(e)))
            if e.code().as_deref() == Some("28P01")
                || e.message()
                    .to_ascii_lowercase()
                    .contains("unsupported or invalid secret format") =>
        {
            Ok(None)
        }
        Ok(Err(_)) => {
            Err("Runtime connection failed; check TLS, pooler availability and role configuration")
        }
        Err(_) => Err("Runtime connection timed out"),
    }
}
async fn identity(conn: &mut PgConnection, expected: &str) -> Result<()> {
    let (role, db): (String, String) =
        sqlx::query_as("SELECT current_user::text, current_database()::text")
            .fetch_one(conn)
            .await
            .map_err(|_| "Cannot verify database identity")?;
    if role != expected || db != "postgres" {
        return Err("Connected database identity does not match the selected target");
    }
    Ok(())
}
async fn role_exists(conn: &mut PgConnection) -> Result<bool> {
    let role: Option<(bool,)> = sqlx::query_as(
        "SELECT rolcanlogin AND NOT rolsuper AND NOT rolcreatedb AND NOT rolcreaterole
         AND NOT rolbypassrls AND NOT rolreplication
         AND NOT EXISTS (SELECT 1 FROM pg_auth_members m WHERE m.member = r.oid)
         AND NOT EXISTS (SELECT 1 FROM pg_namespace n WHERE n.nspowner = r.oid)
         AND NOT EXISTS (SELECT 1 FROM pg_class c WHERE c.relowner = r.oid AND c.relpersistence <> 't')
         FROM pg_roles r WHERE rolname = 'hsi_app'"
    ).fetch_optional(conn).await.map_err(|_| "Cannot inspect runtime role attributes")?;
    match role {
        Some((true,)) => Ok(true),
        Some((false,)) => {
            Err("hsi_app has elevated attributes, memberships or ownership; review it before setup")
        }
        None => Ok(false),
    }
}
async fn restricted(conn: &mut PgConnection, require_grants: bool) -> Result<()> {
    let (safe, ready): (bool, bool) = sqlx::query_as(
        "SELECT
          NOT COALESCE(has_schema_privilege('hsi_app', to_regnamespace('hsi'), 'CREATE'), false)
          AND NOT COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.users'), 'INSERT,DELETE,TRUNCATE,REFERENCES,TRIGGER,UPDATE'), false)
          AND NOT COALESCE(has_any_column_privilege('hsi_app', to_regclass('hsi.users'), 'INSERT,REFERENCES'), false)
          AND NOT COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.sessions'), 'DELETE,TRUNCATE,REFERENCES,TRIGGER,UPDATE'), false)
          AND NOT EXISTS (SELECT 1 FROM unnest(ARRAY['id','email','display_name','is_active','singleton','created_at']) col
            WHERE has_column_privilege('hsi_app', to_regclass('hsi.users'), col, 'UPDATE'))
          AND NOT EXISTS (SELECT 1 FROM unnest(ARRAY['id','user_id','token_hash','created_at','expires_at']) col
            WHERE has_column_privilege('hsi_app', to_regclass('hsi.sessions'), col, 'UPDATE')),
          COALESCE(has_schema_privilege('hsi_app', to_regnamespace('hsi'), 'USAGE'), false)
          AND COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.users'), 'SELECT'), false)
          AND COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.sessions'), 'SELECT'), false)
          AND COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.sessions'), 'INSERT'), false)
          AND COALESCE(has_column_privilege('hsi_app', to_regclass('hsi.users'), 'password_hash', 'UPDATE'), false)
          AND COALESCE(has_column_privilege('hsi_app', to_regclass('hsi.users'), 'credential_version', 'UPDATE'), false)
          AND COALESCE(has_column_privilege('hsi_app', to_regclass('hsi.users'), 'password_changed_at', 'UPDATE'), false)
          AND COALESCE(has_column_privilege('hsi_app', to_regclass('hsi.users'), 'updated_at', 'UPDATE'), false)
          AND COALESCE(has_column_privilege('hsi_app', to_regclass('hsi.sessions'), 'revoked_at', 'UPDATE'), false)"
    ).fetch_one(conn).await.map_err(|_| "Cannot inspect HSI permissions")?;
    if !safe {
        return Err(
            "hsi_app has broader HSI privileges than permitted; review grants manually before continuing",
        );
    }
    if require_grants && !ready {
        return Err("Required runtime grants are missing");
    }
    Ok(())
}
// Only fixed setting names and values are ever interpolated into SET LOCAL.
const REQUIRED_LOG_SETTINGS: &[(&str, &str)] = &[
    ("log_statement", "none"),
    ("log_min_duration_statement", "-1"),
    ("log_min_error_statement", "panic"),
    ("log_min_messages", "fatal"),
];

fn safe_code(code: Option<&str>) -> &str {
    code.filter(|code| {
        code.len() == 5
            && code
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    })
    .unwrap_or("unavailable")
}
fn diagnostic(setting: &str, error: &sqlx::Error) -> String {
    let code = error.as_database_error().and_then(|e| e.code());
    let code = safe_code(code.as_deref());
    if setting == "ALTER ROLE hsi_app" || setting.starts_with("Password transaction") {
        format!(
            "{setting}: SQLSTATE {code}. Check role administration privileges and transaction status."
        )
    } else {
        format!(
            "{setting}: SQLSTATE {code}. Check the managed role's permission to inspect or set this parameter."
        )
    }
}

fn needs_sample_control(duration: &str, rate: &str) -> std::result::Result<bool, String> {
    let duration = duration
        .parse::<i64>()
        .map_err(|_| "Cannot validate log_min_duration_sample".to_owned())?;
    let rate = rate
        .parse::<f64>()
        .map_err(|_| "Cannot validate log_statement_sample_rate".to_owned())?;
    if duration < -1 || !(0.0..=1.0).contains(&rate) {
        return Err("Invalid effective statement sampling settings".into());
    }
    Ok(duration >= 0 && rate > 0.0)
}

async fn effective(
    conn: &mut PgConnection,
    name: &str,
) -> std::result::Result<Option<String>, String> {
    sqlx::query_scalar("SELECT setting FROM pg_settings WHERE name = $1")
        .bind(name)
        .fetch_optional(conn)
        .await
        .map_err(|e| diagnostic(name, &e))
}

async fn protect_setting(
    conn: &mut PgConnection,
    name: &str,
    value: &str,
) -> std::result::Result<(), String> {
    if effective(conn, name).await?.as_deref() == Some(value) {
        return Ok(());
    }
    // Callers supply only constants from the protection plan below.
    let statement = format!("SET LOCAL {name} = '{value}'");
    sqlx::raw_sql(&statement)
        .execute(&mut *conn)
        .await
        .map_err(|e| diagnostic(name, &e))?;
    if effective(conn, name).await?.as_deref() != Some(value) {
        return Err(format!(
            "{name}: effective value could not be verified (SQLSTATE unavailable)."
        ));
    }
    Ok(())
}

async fn protect_transaction(conn: &mut PgConnection) -> std::result::Result<(), String> {
    let transaction_rate = effective(conn, "log_transaction_sample_rate")
        .await?
        .ok_or("Cannot inspect log_transaction_sample_rate")?;
    if transaction_rate.parse::<f64>().ok() != Some(0.0) {
        return Err(
            "log_transaction_sample_rate must be 0 before starting the password transaction."
                .into(),
        );
    }
    for &(name, value) in REQUIRED_LOG_SETTINGS {
        protect_setting(conn, name, value).await?;
    }
    let duration = effective(conn, "log_min_duration_sample")
        .await?
        .ok_or("Cannot inspect log_min_duration_sample")?;
    let rate = effective(conn, "log_statement_sample_rate")
        .await?
        .ok_or("Cannot inspect log_statement_sample_rate")?;
    if needs_sample_control(&duration, &rate)? {
        protect_setting(conn, "log_min_duration_sample", "-1").await?;
    }
    for name in ["pgaudit.log", "pg_stat_statements.track"] {
        if effective(conn, name).await?.is_some() {
            protect_setting(conn, name, "none").await?;
        }
    }
    // Recheck the complete effective configuration immediately before issuing
    // the credential statement. No verifier has been sent at this point.
    for &(name, value) in REQUIRED_LOG_SETTINGS {
        if effective(conn, name).await?.as_deref() != Some(value) {
            return Err(format!(
                "{name}: protection is no longer effective (SQLSTATE unavailable)."
            ));
        }
    }
    let duration = effective(conn, "log_min_duration_sample")
        .await?
        .ok_or("Cannot verify log_min_duration_sample")?;
    let rate = effective(conn, "log_statement_sample_rate")
        .await?
        .ok_or("Cannot verify log_statement_sample_rate")?;
    if needs_sample_control(&duration, &rate)? {
        return Err("log_min_duration_sample remains active; password change stopped.".into());
    }
    for name in ["pgaudit.log", "pg_stat_statements.track"] {
        if effective(conn, name)
            .await?
            .is_some_and(|value| value != "none")
        {
            return Err(format!(
                "{name}: protection is no longer effective (SQLSTATE unavailable)."
            ));
        }
    }
    // ALTER ROLE below is a simple statement with no bind parameters.
    // Parameter logging settings therefore carry no credential values.
    Ok(())
}

async fn set_password(conn: &mut PgConnection, password: &str) -> Result<()> {
    let mut tx = conn
        .begin()
        .await
        .map_err(|_| "Cannot begin protected password transaction")?;
    let result: std::result::Result<(), String> = async {
        protect_transaction(&mut tx).await?;
        let verifier = scram::new_verifier(password).map_err(str::to_owned)?;
        let statement = Zeroizing::new(format!(
            "ALTER ROLE hsi_app PASSWORD '{}'",
            verifier.as_str()
        ));
        sqlx::raw_sql(&statement)
            .execute(&mut *tx)
            .await
            .map_err(|e| diagnostic("ALTER ROLE hsi_app", &e))?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => tx.commit().await.map_err(|e| {
            eprintln!("{}", diagnostic("Password transaction commit", &e));
            "Password transaction commit failed; verify the staged credential before retrying"
        }),
        Err(message) => {
            if let Err(error) = tx.rollback().await {
                eprintln!("{}", diagnostic("Password transaction rollback", &error));
            }
            eprintln!("{message}");
            Err("Password transaction failed; setup stopped with the recovery credential preserved")
        }
    }
}

fn root_path(values: &Values) -> Result<Option<String>> {
    let Some(path) = get(values, "DATABASE_SSL_ROOT_CERT") else {
        return Ok(None);
    };
    if !Path::new(path).is_file() {
        if prompt("Configured CA file is missing. Type REPLACE CA PATH to choose another: ")?
            != "REPLACE CA PATH"
        {
            return Err("Configured CA path was left unchanged");
        }
        let replacement = prompt("Trusted CA certificate path (Enter for built-in trust): ")?;
        if replacement.is_empty() {
            return Ok(None);
        }
        if !Path::new(&replacement).is_file() {
            return Err("CA certificate file does not exist");
        }
        return Ok(Some(replacement.replace('\\', "/")));
    }
    Ok(Some(path.to_owned()))
}
pub async fn run() -> Result<()> {
    if [
        "DATABASE_URL",
        "MIGRATION_DATABASE_URL",
        "CSRF_SECRET",
        "DATABASE_SSL_ROOT_CERT",
    ]
    .iter()
    .any(|key| std::env::var_os(key).is_some_and(|v| !v.is_empty()))
    {
        return Err(
            "Clear database and CSRF environment overrides in this shell before setup; local files must be authoritative",
        );
    }
    let files = Files::new()?;
    let _lock = files.lock()?;
    let runtime = files.read(".env")?;
    let migration = files.read(".env.migration")?;
    let pending = files.read(".env.setup-pending")?;
    let misplaced_admin = get(&runtime, "MIGRATION_DATABASE_URL");
    if let (Some(a), Some(b)) = (misplaced_admin, get(&migration, "MIGRATION_DATABASE_URL"))
        && a != b
    {
        return Err("Conflicting administrative credentials exist in the two environment files");
    }
    let mut admin_url = Zeroizing::new(
        get(&migration, "MIGRATION_DATABASE_URL")
            .or(misplaced_admin)
            .unwrap_or("")
            .to_owned(),
    );
    if !admin_url.is_empty() && Target::parse(&admin_url, true).is_err() {
        if prompt(
            "Existing administrative configuration is not a Session pooler target. Type REPLACE ADMIN CONFIG to select a new target: ",
        )? != "REPLACE ADMIN CONFIG"
        {
            return Err("Administrative configuration was left unchanged");
        }
        admin_url = Zeroizing::new(String::new());
    }
    if admin_url.is_empty() {
        admin_url = Zeroizing::new(
            rpassword::prompt_password("Supabase Session pooler URL (input hidden): ")
                .map_err(|_| "Cannot read the Session pooler URL")?,
        );
    }
    let mut target = Target::parse(&admin_url, true)?;
    if target.needs_password() {
        let password = Zeroizing::new(
            rpassword::prompt_password("Original Supabase database password: ")
                .map_err(|_| "Cannot read the database password")?,
        );
        if password.is_empty() {
            return Err("Database password cannot be empty");
        }
        admin_url = target.with_password(&password, false)?;
        target = Target::parse(&admin_url, true)?;
    }
    let mut admin_root = root_path(&migration)?;
    let runtime_root = root_path(&runtime)?;
    if admin_root.is_none() {
        let detected = std::env::var_os("USERPROFILE")
            .map(std::path::PathBuf::from)
            .map(|p| p.join(".hsi/certs/prod-ca-2021.crt"))
            .filter(|p| p.is_file());
        admin_root = if let Some(path) = runtime_root.as_ref() {
            Some(path.clone())
        } else if let Some(path) = detected {
            Some(path.to_string_lossy().replace('\\', "/"))
        } else {
            let path = prompt("Trusted CA certificate path (Enter for system trust): ")?;
            if path.is_empty() {
                None
            } else {
                if !Path::new(&path).is_file() {
                    return Err("CA certificate file does not exist");
                }
                Some(path.replace('\\', "/"))
            }
        };
    }
    let runtime_root = runtime_root.or_else(|| admin_root.clone());
    let csrf = match get(&runtime, "CSRF_SECRET") {
        Some(value) => {
            if !STANDARD.decode(value).is_ok_and(|b| b.len() >= 32) {
                return Err("Existing CSRF_SECRET is invalid; repair it before setup");
            }
            Zeroizing::new(value.to_owned())
        }
        None => {
            let mut bytes = Zeroizing::new([0u8; 32]);
            use rand::{RngCore, rngs::OsRng};
            OsRng.fill_bytes(bytes.as_mut());
            Zeroizing::new(STANDARD.encode(bytes.as_ref()))
        }
    };
    let mut existing_runtime = get(&runtime, "DATABASE_URL").map(|s| Zeroizing::new(s.to_owned()));
    let pending_url = get(&pending, "DATABASE_URL").map(|s| Zeroizing::new(s.to_owned()));
    if let Some(raw) = existing_runtime.as_ref()
        && !Target::parse(raw, false)
            .is_ok_and(|candidate| candidate.same_project(&target) && !candidate.needs_password())
    {
        if prompt(
            "Existing runtime configuration targets a different or invalid connection. Type REPLACE RUNTIME CONFIG to replace it after verification: ",
        )? != "REPLACE RUNTIME CONFIG"
        {
            return Err("Runtime configuration was left unchanged");
        }
        existing_runtime = None;
    }
    for raw in [existing_runtime.as_deref(), pending_url.as_deref()]
        .into_iter()
        .flatten()
    {
        let candidate = Target::parse(raw, false)?;
        if !candidate.same_project(&target) || candidate.needs_password() {
            return Err(
                "Existing runtime or recovery configuration does not match the selected project",
            );
        }
    }
    let mut admin = match connect(&admin_url, admin_root.as_deref()).await {
        Ok(conn) => conn,
        Err("Database authentication failed") => {
            if prompt("Type REPLACE ADMIN PASSWORD to enter a different password: ")?
                != "REPLACE ADMIN PASSWORD"
            {
                return Err("Administrative credentials were left unchanged");
            }
            let password = Zeroizing::new(
                rpassword::prompt_password("Original Supabase database password: ")
                    .map_err(|_| "Cannot read the database password")?,
            );
            if password.is_empty() {
                return Err("Database password cannot be empty");
            }
            admin_url = target.with_password(&password, false)?;
            connect(&admin_url, admin_root.as_deref()).await?
        }
        Err(message) => return Err(message),
    };
    identity(&mut admin, "postgres").await?;
    println!("Verified TLS target");
    println!("  Host: {}:5432", target.host);
    println!(
        "  Project: {} | Database: postgres | Admin: postgres",
        target.project
    );
    if prompt("Type the project reference to authorize setup: ")? != target.project {
        return Err("Target confirmation did not match");
    }
    // Preserve all unrelated settings. Administrative secrets never enter runtime .env.
    files.update(
        ".env.migration",
        include_str!("../../.env.migration.example"),
        &[
            ("MIGRATION_DATABASE_URL", &admin_url),
            (
                "DATABASE_SSL_ROOT_CERT",
                admin_root.as_deref().unwrap_or(""),
            ),
        ],
    )?;
    let exists = role_exists(&mut admin).await?;
    if exists {
        restricted(&mut admin, false).await?;
    }
    let mut chosen = None;
    if exists
        && let Some(raw) = pending_url.as_ref()
        && let Some(mut conn) = runtime_connect(raw, runtime_root.as_deref()).await?
    {
        identity(&mut conn, "hsi_app").await?;
        chosen = Some(raw.clone());
    }
    if exists
        && chosen.is_none()
        && let Some(raw) = existing_runtime.as_ref()
        && let Some(mut conn) = runtime_connect(raw, runtime_root.as_deref()).await?
    {
        identity(&mut conn, "hsi_app").await?;
        chosen = Some(raw.clone());
    }
    if chosen.is_none() {
        if exists
            && prompt(
                "Existing hsi_app has no verified local credential. Type ROTATE hsi_app to change its password: ",
            )? != "ROTATE hsi_app"
        {
            return Err("Existing runtime password was left unchanged");
        }
        let new_url = if let Some(raw) = pending_url.as_ref() {
            raw.clone()
        } else {
            let password = scram::random_secret();
            let url = target.with_password(&password, true)?;
            files.update(".env.setup-pending", "", &[("DATABASE_URL", &url)])?;
            url
        };
        if !exists {
            sqlx::query("CREATE ROLE hsi_app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT NOBYPASSRLS")
                .execute(&mut admin).await.map_err(|_| "Cannot create the restricted runtime role")?;
        }
        // Decode the staged URL's password through SQLx's URL representation.
        let password = target::password_from_url(&new_url)?;
        set_password(&mut admin, &password).await?;
        // Supavisor may briefly cache the previous verifier after rotation.
        for attempt in 0..4 {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
            if let Some(mut conn) = runtime_connect(&new_url, runtime_root.as_deref()).await? {
                identity(&mut conn, "hsi_app").await?;
                chosen = Some(new_url.clone());
                break;
            }
        }
        if chosen.is_none() {
            return Err(
                "Runtime authentication is not ready; recovery credential is saved for a safe rerun",
            );
        }
    }
    let runtime_url = chosen.ok_or("No verified runtime connection")?;
    administration::migrate(&mut admin).await?;
    restricted(&mut admin, false).await?;
    administration::grant_runtime(&mut admin).await?;
    restricted(&mut admin, true).await?;
    if !role_exists(&mut admin).await? {
        return Err("Runtime role disappeared");
    }
    let mut runtime_conn = connect(&runtime_url, runtime_root.as_deref()).await?;
    identity(&mut runtime_conn, "hsi_app").await?;
    sqlx::query("SELECT u.id, u.password_hash, u.credential_version, s.token_hash FROM hsi.users u LEFT JOIN hsi.sessions s ON s.user_id = u.id LIMIT 0")
        .execute(&mut runtime_conn).await.map_err(|_| "Runtime schema verification failed")?;
    sqlx::query("SELECT p.id, m.id, s.id, i.product_id FROM hsi.products p CROSS JOIN hsi.stock_movements m CROSS JOIN hsi.sales s CROSS JOIN hsi.sale_items i LIMIT 0")
        .execute(&mut runtime_conn).await.map_err(|_| "Runtime business schema verification failed")?;
    let mut updates: Vec<(&str, &str)> = vec![
        ("DATABASE_URL", &runtime_url),
        ("CSRF_SECRET", &csrf),
        (
            "DATABASE_SSL_ROOT_CERT",
            runtime_root.as_deref().unwrap_or(""),
        ),
    ];
    if misplaced_admin.is_some() {
        updates.push(("MIGRATION_DATABASE_URL", ""));
    }
    files.update(".env", include_str!("../../.env.example"), &updates)?;
    if pending_url
        .as_ref()
        .is_none_or(|p| p.as_str() == runtime_url.as_str())
    {
        files.remove_pending()?;
    } else {
        println!("A different recovery file was retained for review.");
    }
    let provisioned = administration::provision_owner(&mut admin).await?;
    restricted(&mut admin, true).await?;
    if !administration::owner_exists(&mut admin).await? {
        return Err("Owner verification failed");
    }
    println!("Setup verified: TLS, runtime connection, migrations, restricted grants and owner.");
    println!(
        "{}",
        if provisioned {
            "Owner created."
        } else {
            "Existing owner preserved."
        }
    );
    println!("From backend: cargo run --locked --bin hsi-backend");
    println!("From frontend: npm run dev");
    Ok(())
}

#[cfg(test)]
mod logging_tests {
    use super::*;

    #[test]
    fn sampling_only_requires_control_when_statement_text_can_be_sampled() {
        assert!(!needs_sample_control("-1", "1").unwrap());
        assert!(!needs_sample_control("0", "0").unwrap());
        assert!(needs_sample_control("0", "0.5").unwrap());
        assert!(needs_sample_control("invalid", "1").is_err());
        assert!(needs_sample_control("-1", "2").is_err());
    }

    #[test]
    fn diagnostics_never_include_database_error_text() {
        assert_eq!(safe_code(Some("42501")), "42501");
        assert_eq!(safe_code(Some("secret")), "unavailable");
        assert_eq!(safe_code(None), "unavailable");
        let error = sqlx::Error::Protocol("sensitive detail".into());
        let message = diagnostic("log_min_duration_sample", &error);
        assert!(message.contains("log_min_duration_sample"));
        assert!(message.contains("SQLSTATE unavailable"));
        assert!(!message.contains("sensitive detail"));
    }

    #[test]
    fn redundant_parameter_logging_controls_are_excluded() {
        assert!(
            !REQUIRED_LOG_SETTINGS
                .iter()
                .any(|(name, _)| name.starts_with("log_parameter_"))
        );
    }
}
