//! The state of the router (design D2, D14).

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use recipe_app::error::AppError;
use recipe_app::identity::IdentityContext;
use recipe_app::machine_link::new_load_request_id;
use recipe_app::ports::{CredentialCipher, MachineLinkStore, ReadOnlySwitch, SecurityEventSink};
use recipe_domain::identity::KeyRing;
use recipe_domain::machine_link::LoadRequestId;
use tokio::sync::Semaphore;

use crate::i18n::{BundleReason, Bundles};
use crate::settings::WebSettings;

/// The flag of the read-only mode (`reliability.md` 7.8, Assumption A24).
///
/// The type solves one problem: the disk check of a background job and the gate of every request
/// must share one flag without a lock. A clone shares the flag. It starts off.
#[derive(Clone, Debug, Default)]
pub struct ReadOnlyMode(Arc<AtomicBool>);

impl ReadOnlyMode {
    /// Return true when the system is in read-only mode.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    /// Turn the read-only mode on or off. The disk check calls it.
    pub fn set(&self, on: bool) {
        self.0.store(on, Ordering::SeqCst);
    }
}

/// The jobs of `recipe-app` set and read the flag through the port, so they need no
/// `recipe-web` type.
impl ReadOnlySwitch for ReadOnlyMode {
    fn set(&self, on: bool) {
        Self::set(self, on);
    }

    fn is_on(&self) -> bool {
        Self::is_on(self)
    }
}

/// The shared state of every handler and layer.
///
/// The type solves one problem: axum clones the state for each request, so the clone must be cheap
/// and the state must be `Send + Sync`. Every field is a handle that a clone shares.
#[derive(Clone)]
pub struct WebState {
    identity: IdentityContext,
    settings: Arc<WebSettings>,
    read_only: ReadOnlyMode,
    bundles: Arc<Bundles>,
    csrf_keys: Arc<KeyRing>,
    security: Arc<dyn SecurityEventSink>,
    credential_cipher: Option<Arc<dyn CredentialCipher>>,
    machine_link_store: Option<Arc<dyn MachineLinkStore>>,
    value_body_permits: Arc<Semaphore>,
    /// The function that gives the id of a fresh load form.
    ///
    /// The field solves one problem: a test must make the read of random bytes fail, and a plain
    /// function pointer is the smallest seam for it. The default is `new_load_request_id`.
    load_request_ids: fn() -> Result<LoadRequestId, AppError>,
}

impl WebState {
    /// Build the state. The read-only mode is off.
    ///
    /// `csrf_keys` is the key file `csrf_signing_key`, the newest key first. The sink that records
    /// the event `csrf_rejected` is the sink of the `AppContext` inside `identity`, so the use
    /// cases and the CSRF layer always write to one sink.
    ///
    /// `value_body_permits` is clamped to the range from 1 to `Semaphore::MAX_PERMITS`. A larger
    /// count makes `Semaphore::new` panic (no panic path, `reliability.md` §2). A count of 0 makes
    /// every request on the value routes wait until its timeout.
    ///
    /// # Errors
    ///
    /// Returns the [`BundleReason`] of the first text bundle that does not load.
    pub fn new(
        identity: IdentityContext,
        settings: WebSettings,
        csrf_keys: KeyRing,
    ) -> Result<Self, BundleReason> {
        let security = identity.app().security();
        let permits = settings.value_body_permits.clamp(1, Semaphore::MAX_PERMITS);
        let value_body_permits = Arc::new(Semaphore::new(permits));
        Ok(Self {
            identity,
            settings: Arc::new(settings),
            read_only: ReadOnlyMode::default(),
            bundles: Arc::new(Bundles::load()?),
            csrf_keys: Arc::new(csrf_keys),
            security,
            credential_cipher: None,
            machine_link_store: None,
            value_body_permits,
            load_request_ids: new_load_request_id,
        })
    }

    /// Return the state with the cipher that seals and opens the PLC passwords (ADR-0154 (g)).
    ///
    /// The method solves one problem: the adapter `AesGcmCipher` needs a key file that only
    /// `recipe-server` loads, so the server hands it over after `new`. A state without a cipher
    /// refuses every route that seals or opens a password with `E-WEB-010` and writes nothing.
    #[must_use]
    pub fn with_credential_cipher(self, cipher: Arc<dyn CredentialCipher>) -> Self {
        Self {
            credential_cipher: Some(cipher),
            ..self
        }
    }

    /// Return the cipher of the PLC passwords, or `None` when the server did not hand one over.
    #[must_use]
    pub fn credential_cipher(&self) -> Option<Arc<dyn CredentialCipher>> {
        self.credential_cipher.clone()
    }

    /// Return the state with the store that applies the status reports of the adapters
    /// (ADR-0227).
    ///
    /// The method solves one problem: the store is the fifth write port and `AppContext::new`
    /// does not carry it, so `recipe-server` hands it over after `new`. A state without a store
    /// refuses the report route with `E-WEB-010` and writes nothing.
    #[must_use]
    pub fn with_machine_link_store(self, store: Arc<dyn MachineLinkStore>) -> Self {
        Self {
            machine_link_store: Some(store),
            ..self
        }
    }

    /// Return the store of the link state, or `None` when the server did not hand one over.
    #[must_use]
    pub(crate) fn machine_link_store(&self) -> Option<Arc<dyn MachineLinkStore>> {
        self.machine_link_store.clone()
    }

    /// Return the state with `ids` as the function that gives the id of a fresh load form.
    ///
    /// The method exists only in test code, so no production caller replaces the function.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn with_load_request_ids(
        self,
        ids: fn() -> Result<LoadRequestId, AppError>,
    ) -> Self {
        Self {
            load_request_ids: ids,
            ..self
        }
    }

    /// Return the id of a fresh load form, or the error of the read of random bytes.
    ///
    /// # Errors
    ///
    /// Returns `AppError::TaskFailed` with the stage `Token` (`E-WEB-011`) when the read of the
    /// random bytes fails.
    pub(crate) fn next_load_request_id(&self) -> Result<LoadRequestId, AppError> {
        (self.load_request_ids)()
    }

    /// Return the keys that sign the pre-session CSRF cookie.
    #[must_use]
    pub fn csrf_keys(&self) -> &KeyRing {
        &self.csrf_keys
    }

    /// Return the sink of security events.
    #[must_use]
    pub fn security(&self) -> &dyn SecurityEventSink {
        self.security.as_ref()
    }

    /// Return the text bundles of both languages.
    #[must_use]
    pub fn bundles(&self) -> &Bundles {
        &self.bundles
    }

    /// Return the context of the identity use cases.
    #[must_use]
    pub const fn identity(&self) -> &IdentityContext {
        &self.identity
    }

    /// Return the semaphore of the value body permits (`http.value_body_permits`, ADR-0211 (n)).
    #[must_use]
    pub(crate) fn value_body_permits(&self) -> &Arc<Semaphore> {
        &self.value_body_permits
    }

    /// Return the web settings.
    #[must_use]
    pub fn settings(&self) -> &WebSettings {
        &self.settings
    }

    /// Return the flag of the read-only mode.
    #[must_use]
    pub const fn read_only(&self) -> &ReadOnlyMode {
        &self.read_only
    }
}

impl fmt::Debug for WebState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebState")
            .field("read_only", &self.read_only)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
