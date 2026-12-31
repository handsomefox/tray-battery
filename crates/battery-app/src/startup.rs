use crate::tray::{alert, confirm};
use app_autostart::{Entry, Error, Status};

pub(super) struct Startup(Result<Entry, Error>);

impl Startup {
    pub(super) fn read() -> Self {
        Self(Entry::read("tray-battery"))
    }

    pub(super) fn menu(&self) -> (&'static str, bool) {
        match self.0.as_ref().map(Entry::status) {
            Ok(Status::OtherLocation(_)) => ("Repair Start with &Windows…", false),
            Ok(Status::Conflict) | Err(_) => ("Start with &Windows unavailable…", false),
            Ok(status) => ("Start with &Windows", status == &Status::Registered),
        }
    }

    pub(super) fn toggle(self) {
        if let Err(error) = self.0.and_then(toggle_entry) {
            alert(&error.to_string());
        }
    }
}

fn toggle_entry(entry: Entry) -> Result<(), Error> {
    match entry.status() {
        Status::Registered => entry.disable(),
        Status::Missing => entry.enable(),
        Status::OtherLocation(old) => {
            let question = format!(
                "Windows starts another copy at sign-in.\n\n{}\n\nStart this copy instead?",
                old.display()
            );
            if confirm(&question) {
                entry.enable()?;
            }
            Ok(())
        }
        Status::Conflict => Err(Error::Conflict),
    }
}
