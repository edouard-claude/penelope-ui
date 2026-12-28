use penelope_companion::authentication::{Session, Upload};
use std::{
    sync::{Arc, Mutex},
    time::SystemTime,
};

#[uniffi::remote(Record)]
pub struct Upload {
    pub id: String,
    pub thread: String,
    pub size: i64,
    pub extension: String,
}

#[derive(uniffi::Object, Default)]
pub struct PhoneSession(Mutex<Session>);

#[uniffi::export]
impl PhoneSession {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::default()
    }

    pub fn admin_active(&self) -> bool {
        self.0
            .lock()
            .is_ok_and(|s| s.admin_active(SystemTime::now()))
    }
    pub fn start_upload(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.start_upload();
        }
    }
    pub fn requires_auth(&self, limited: bool, upload: Option<Upload>) -> bool {
        self.0
            .lock()
            .map(|s| s.requires_auth(limited, upload.as_ref(), SystemTime::now()))
            .unwrap_or(true)
    }
    pub fn authenticated(&self, limited: bool, upload: Option<Upload>) {
        if let Ok(mut s) = self.0.lock() {
            s.authenticated(limited, upload, SystemTime::now());
        }
    }
}
