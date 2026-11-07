use super::*;
pub fn cookie_header(cookies: &Value, target: &Url) -> String {
    // Chrome already scopes this list. Defend against stale/overbroad protocol peers too.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    let host = target.host_str().unwrap_or("");
    let mut selected: Vec<_> = cookies["cookies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| {
            let domain = c["domain"].as_str().unwrap_or(host);
            let domain_ok = if let Some(d) = domain.strip_prefix('.') {
                host == d || host.ends_with(&format!(".{d}"))
            } else {
                host == domain
            };
            let path = c["path"].as_str().unwrap_or("/");
            let path_ok = target.path() == path
                || target
                    .path()
                    .strip_prefix(path)
                    .is_some_and(|rest| path.ends_with('/') || rest.starts_with('/'));
            domain_ok
                && path_ok
                && (c["secure"] != true || target.scheme() == "https")
                && c["expires"]
                    .as_f64()
                    .is_none_or(|expiry| expiry < 0.0 || expiry > now)
        })
        .collect();
    selected.sort_by_key(|c| std::cmp::Reverse(c["path"].as_str().unwrap_or("/").len()));
    selected
        .into_iter()
        .filter_map(|c| {
            let (n, v) = (c["name"].as_str()?, c["value"].as_str()?);
            (!n.contains(['\r', '\n', ';']) && !v.contains(['\r', '\n', ';']))
                .then(|| format!("{n}={v}"))
        })
        .collect::<Vec<_>>()
        .join("; ")
}
pub fn set_cookie(raw: &str, url: &Url) -> Result<Value, String> {
    let cookie =
        cookie::Cookie::parse(raw.to_owned()).map_err(|e| format!("invalid Set-Cookie: {e}"))?;
    let mut params = json!({"name":cookie.name(),"value":cookie.value(),"url":url.as_str(),"secure":cookie.secure().unwrap_or(false),"httpOnly":cookie.http_only().unwrap_or(false)});
    if let Some(domain) = cookie.domain() {
        let domain = domain.trim_start_matches('.');
        let host = url.host_str().unwrap_or("");
        if host != domain && !host.ends_with(&format!(".{domain}")) {
            return Err("Set-Cookie domain does not match response host".into());
        }
        params["domain"] = json!(format!(".{domain}"));
    }
    let default_path = url
        .path()
        .rsplit_once('/')
        .map(|(p, _)| if p.is_empty() { "/" } else { p })
        .unwrap_or("/");
    params["path"] = json!(cookie
        .path()
        .filter(|p| p.starts_with('/'))
        .unwrap_or(default_path));
    if let Some(site) = cookie.same_site() {
        params["sameSite"] = json!(site.to_string());
    }
    if let Some(age) = cookie.max_age() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();
        params["expires"] = json!(if age.whole_seconds() <= 0 {
            1.0
        } else {
            now + age.whole_seconds() as f64
        });
    } else if let Some(expiry) = cookie.expires_datetime() {
        params["expires"] = json!(expiry.unix_timestamp() as f64);
    }
    Ok(params)
}
