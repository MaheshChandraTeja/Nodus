use keyring::Entry;

#[derive(thiserror::Error, Debug)]
pub enum SecretError {
    #[error("keyring error: {0}")]
    Keyring(#[from] keyring::Error),
}

pub type SecretResult<T> = Result<T, SecretError>;

fn entry(key: &str) -> SecretResult<Entry> {
    
    Ok(Entry::new("com.nodus.app", key)?)
}

pub fn get(key: &str) -> SecretResult<Option<String>> {
    let e = entry(key)?;
    match e.get_password() {
        Ok(p) => Ok(Some(p)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(SecretError::Keyring(e)),
    }
}

pub fn set(key: &str, value: &str) -> SecretResult<()> {
    entry(key)?.set_password(value)?;
    Ok(())
}

pub fn delete(key: &str) -> SecretResult<()> {
    match entry(key)?.delete_password() {
        Ok(_) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(SecretError::Keyring(e)),
    }
}

