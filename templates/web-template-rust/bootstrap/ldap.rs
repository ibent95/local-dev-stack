use crate::config::ldap::LdapSettings;
use crate::shared::ldap::LdapService;

/// Check the optional LDAP connection and bind at startup.
pub async fn configure() -> Result<Option<LdapService>, Box<dyn std::error::Error>> {
    let Some(connection) = LdapSettings::from_env()?.connection()? else {
        return Ok(None);
    };
    let service = LdapService::new(
        connection.url,
        connection.starttls,
        connection.timeout,
        connection.bind,
    );
    service.probe().await?;
    Ok(Some(service))
}
