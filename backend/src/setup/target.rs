use url::Url;
use zeroize::Zeroizing;

pub struct Target {
    url: Url,
    pub host: String,
    pub project: String,
}
impl Target {
    pub fn parse(raw: &str, admin: bool) -> Result<Self, &'static str> {
        let url = Url::parse(raw).map_err(|_| "Invalid Session pooler URL")?;
        let host = url.host_str().ok_or("Missing pooler hostname")?.to_owned();
        let prefix = host
            .strip_suffix(".pooler.supabase.com")
            .ok_or("Use the Supabase Session pooler hostname")?;
        if !matches!(url.scheme(), "postgres" | "postgresql")
            || !prefix.starts_with("aws-")
            || !prefix
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            || url.port().unwrap_or(5432) != 5432
            || url.path() != "/postgres"
            || url.fragment().is_some()
            || url.query_pairs().any(|(k, v)| {
                k != "sslmode" || !matches!(v.as_ref(), "require" | "verify-full" | "verify-ca")
            })
        {
            return Err("Use a verified Session pooler URL on port 5432 for the postgres database");
        }
        let role = if admin { "postgres." } else { "hsi_app." };
        let project = url
            .username()
            .strip_prefix(role)
            .ok_or("Unexpected pooler role name")?
            .to_owned();
        if !(8..=64).contains(&project.len())
            || !project
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err("Invalid Supabase project reference");
        }
        Ok(Self { url, host, project })
    }
    pub fn has_password(&self) -> bool {
        self.url.password().is_some_and(|p| !p.is_empty())
    }
    pub fn needs_password(&self) -> bool {
        !self.has_password()
            || self
                .url
                .password()
                .is_some_and(|p| matches!(p, "[YOUR-PASSWORD]" | "%5BYOUR-PASSWORD%5D"))
    }
    pub fn same_project(&self, other: &Self) -> bool {
        self.host == other.host && self.project == other.project
    }
    pub fn with_password(
        &self,
        password: &str,
        runtime: bool,
    ) -> Result<Zeroizing<String>, &'static str> {
        let mut url = self.url.clone();
        if runtime {
            url.set_username(&format!("hsi_app.{}", self.project))
                .map_err(|_| "Cannot construct runtime connection")?;
        }
        // Encode every byte, including percent and dotenv interpolation characters.
        let encoded: String = password.bytes().map(|b| format!("%{b:02X}")).collect();
        url.set_password(Some(&encoded))
            .map_err(|_| "Cannot construct connection")?;
        url.set_port(Some(5432))
            .map_err(|_| "Cannot set pooler port")?;
        url.set_query(None);
        Ok(Zeroizing::new(url.to_string()))
    }
}
pub fn password_from_url(raw: &str) -> Result<Zeroizing<String>, &'static str> {
    let url = Url::parse(raw).map_err(|_| "Invalid recovery URL")?;
    let encoded = url
        .password()
        .ok_or("Recovery URL has no password")?
        .as_bytes();
    let mut decoded = Zeroizing::new(Vec::new());
    let mut i = 0;
    while i < encoded.len() {
        if encoded[i] == b'%' {
            let hex = encoded
                .get(i + 1..i + 3)
                .ok_or("Invalid recovery password encoding")?;
            let hex = std::str::from_utf8(hex).map_err(|_| "Invalid recovery password encoding")?;
            decoded.push(
                u8::from_str_radix(hex, 16).map_err(|_| "Invalid recovery password encoding")?,
            );
            i += 3;
        } else {
            decoded.push(encoded[i]);
            i += 1;
        }
    }
    if decoded.len() != 43
        || !decoded
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || *c == b'-' || *c == b'_')
    {
        return Err("Recovery password is not a generated ASCII credential");
    }
    let value = std::str::from_utf8(&decoded).map_err(|_| "Invalid recovery password")?;
    Ok(Zeroizing::new(value.to_owned()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restricts_targets_and_encodes_credentials() {
        let raw = "postgresql://postgres.abcdefgh@aws-0-region.pooler.supabase.com:5432/postgres";
        let target = Target::parse(raw, true).unwrap();
        assert!(Target::parse(&raw.replace("5432", "6543"), true).is_err());
        assert!(
            Target::parse(&raw.replace("supabase.com", "supabase.com.evil.test"), true).is_err()
        );
        let runtime = target.with_password("a@b:$%'", true).unwrap();
        let parsed = Target::parse(&runtime, false).unwrap();
        assert!(target.same_project(&parsed));
        assert!(runtime.contains("%40") && runtime.contains("%25"));
        let secret = crate::setup::scram::random_secret();
        let encoded = target.with_password(&secret, true).unwrap();
        let decoded = password_from_url(&encoded).unwrap();
        assert!(decoded.as_str() == secret.as_str());
        assert!(password_from_url(&runtime).is_err());
    }
}
