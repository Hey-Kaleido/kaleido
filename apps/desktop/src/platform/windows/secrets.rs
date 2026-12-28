//! Credential Manager.
use crate::ports::{Refusal, Secrets};
use std::{ptr, slice};
use windows::{
    Win32::{Foundation::ERROR_NOT_FOUND, Security::Credentials::{CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW, CredWriteW}},
    core::{HSTRING, PWSTR},
};

/// The credentials of the user, locked with their session.
pub struct Vault;

fn target(name: &str) -> HSTRING {
    HSTRING::from(format!("Kaleido/{name}"))
}

impl Secrets for Vault {
    fn read(&self, name: &str) -> Option<String> {
        let mut found = ptr::null_mut::<CREDENTIALW>();
        // SAFETY: Windows fills `found`, which is read before it is freed, once.
        unsafe {
            CredReadW(&target(name), CRED_TYPE_GENERIC, None, &mut found).ok()?;
            let secret = &*found;
            let bytes = if secret.CredentialBlob.is_null() { Vec::new() } else { slice::from_raw_parts(secret.CredentialBlob, secret.CredentialBlobSize as usize).to_vec() };
            CredFree(found.cast());
            String::from_utf8(bytes).ok()
        }
    }
    fn save(&self, name: &str, secret: &str) -> Result<(), Refusal> {
        let (target, user, mut bytes) = (target(name), HSTRING::from("Kaleido"), secret.as_bytes().to_vec());
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(target.as_ptr().cast_mut()),
            UserName: PWSTR(user.as_ptr().cast_mut()),
            CredentialBlobSize: bytes.len() as u32,
            CredentialBlob: bytes.as_mut_ptr(),
            // Stays on this computer instead of following the account to others.
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // SAFETY: every pointer leads to something that outlives the call, which only reads.
        Ok(unsafe { CredWriteW(&credential, 0) }?)
    }
    fn erase(&self, name: &str) -> Result<(), Refusal> {
        // SAFETY: the text ends in zero and outlives the call.
        match unsafe { CredDeleteW(&target(name), CRED_TYPE_GENERIC, None) } {
            Err(error) if error.code() != ERROR_NOT_FOUND.to_hresult() => Err(Refusal::Failed),
            _ => Ok(()),
        }
    }
}
