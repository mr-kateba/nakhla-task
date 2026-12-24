//! The guide's sections that tell how to resolve an error the interface shows,
//! and their addresses on the original project's website, whose released
//! versions keep these headings.

use argus_core::i18n::Locale;

/// A section of the guide that tells how to resolve an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Help {
    /// A protected folder failed the check, for a reason not told.
    Folders,
    FolderWritable,
    FolderOwner,
    FolderLink,
    FolderPermissions,
    /// A file or folder inside a protected folder failed the check.
    FolderItems,
    /// Windows denied the elevated helper access (5).
    AccessDenied,
    StandardAccount,
    TaskRejected,
    AdminRepair,
    OtherOwner,
    ForeignService,
    ServiceStart,
    ServiceDamaged,
    ServiceUpdate,
    SensorDevice,
    TaskmgrConflict,
    TaskmgrRegistry,
    TaskmgrBusy,
}

impl Help {
    pub const ALL: [Help; 19] = [
        Self::Folders,
        Self::FolderWritable,
        Self::FolderOwner,
        Self::FolderLink,
        Self::FolderPermissions,
        Self::FolderItems,
        Self::AccessDenied,
        Self::StandardAccount,
        Self::TaskRejected,
        Self::AdminRepair,
        Self::OtherOwner,
        Self::ForeignService,
        Self::ServiceStart,
        Self::ServiceDamaged,
        Self::ServiceUpdate,
        Self::SensorDevice,
        Self::TaskmgrConflict,
        Self::TaskmgrRegistry,
        Self::TaskmgrBusy,
    ];

    /// The name test controls and step files use.
    pub fn name(self) -> &'static str {
        match self {
            Self::Folders => "folders",
            Self::FolderWritable => "folderWritable",
            Self::FolderOwner => "folderOwner",
            Self::FolderLink => "folderLink",
            Self::FolderPermissions => "folderPermissions",
            Self::FolderItems => "folderItems",
            Self::AccessDenied => "accessDenied",
            Self::StandardAccount => "standardAccount",
            Self::TaskRejected => "taskRejected",
            Self::AdminRepair => "adminRepair",
            Self::OtherOwner => "otherOwner",
            Self::ForeignService => "foreignService",
            Self::ServiceStart => "serviceStart",
            Self::ServiceDamaged => "serviceDamaged",
            Self::ServiceUpdate => "serviceUpdate",
            Self::SensorDevice => "sensorDevice",
            Self::TaskmgrConflict => "taskmgrConflict",
            Self::TaskmgrRegistry => "taskmgrRegistry",
            Self::TaskmgrBusy => "taskmgrBusy",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|help| help.name() == name)
    }

    /// The page and heading in the original project's guide.
    fn section(self) -> &'static str {
        match self {
            Self::Folders => "guide/troubleshooting.md#folder-permissions",
            Self::FolderWritable => "guide/troubleshooting.md#a-folder-is-writable-by-other-accounts",
            Self::FolderOwner => "guide/troubleshooting.md#the-folder-has-the-wrong-owner",
            Self::FolderLink => "guide/troubleshooting.md#the-folder-is-a-symbolic-link-or-junction",
            Self::FolderPermissions => "guide/troubleshooting.md#the-folder-has-no-valid-permissions",
            Self::FolderItems => "guide/troubleshooting.md#files-or-subfolders-have-unsafe-permissions",
            Self::AccessDenied => "guide/troubleshooting.md#access-denied",
            Self::StandardAccount => "guide/troubleshooting.md#the-account-is-not-an-administrator",
            Self::TaskRejected => "guide/troubleshooting.md#the-administrator-startup-task-cannot-be-created",
            Self::AdminRepair => "guide/troubleshooting.md#administrator-startup-needs-repair",
            Self::OtherOwner => "guide/troubleshooting.md#the-service-is-authorized-for-another-account",
            Self::ForeignService => "guide/troubleshooting.md#a-service-with-the-same-name-is-not-from-argus",
            Self::ServiceStart => "guide/settings/permissions.md#service-stopped-or-unable-to-start",
            Self::ServiceDamaged => "guide/settings/permissions.md#damaged-service",
            Self::ServiceUpdate => "guide/settings/permissions.md#starting-and-updating-the-service",
            Self::SensorDevice => "guide/settings/kernel-sensors.md#troubleshooting-the-driver-and-device",
            Self::TaskmgrConflict => "guide/settings/task-manager.md#enabling-replacement",
            Self::TaskmgrRegistry => "guide/settings/task-manager.md#registry-operation-denied",
            Self::TaskmgrBusy => "guide/settings/task-manager.md#program-file-in-use",
        }
    }

    /// The section's address on the original project's website.
    pub fn url(self, homepage: &str, _locale: Locale) -> String {
        let base = "/en/docs/";
        let (file, heading) = self
            .section()
            .split_once('#')
            .expect("a section names its heading");
        let page = file.trim_end_matches(".md");
        let page = page.strip_suffix("README").unwrap_or(page);
        let page = if page.is_empty() || page.ends_with('/') {
            page.to_owned()
        } else {
            format!("{page}/")
        };
        format!(
            "{}{base}{page}#{}",
            homepage.trim_end_matches('/'),
            fragment(heading)
        )
    }
}

/// A failure as the interface tells it, with the guide's section on resolving
/// it where there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guided {
    pub message: String,
    pub help: Option<Help>,
}

impl Guided {
    pub fn new(message: String, help: Option<Help>) -> Self {
        Self { message, help }
    }
}

impl From<String> for Guided {
    fn from(message: String) -> Self {
        Self {
            message,
            help: None,
        }
    }
}

/// A heading's anchor as a URL fragment: non-ASCII letters percent-encoded,
/// so the address survives every way it is handed to the browser.
fn fragment(anchor: &str) -> String {
    let mut out = String::with_capacity(anchor.len() * 3);
    for byte in anchor.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Help, fragment};
    use argus_core::i18n::Locale;

    const HOME: &str = "https://argustask.com";

    #[test]
    fn every_section_has_a_name_and_a_page() {
        let mut names = std::collections::HashSet::new();
        for help in Help::ALL {
            assert!(names.insert(help.name()), "{:?}", help);
            assert_eq!(Help::from_name(help.name()), Some(help));
            let section = help.section();
            assert!(
                section.starts_with("guide/") && section.contains(".md#"),
                "{section}"
            );
        }
        assert_eq!(Help::from_name("guide"), None);
    }

    #[test]
    fn fragments_are_ascii() {
        assert_eq!(
            fragment("نخلة-task"),
            "%D9%86%D8%AE%D9%84%D8%A9-task"
        );
        for help in Help::ALL {
            for locale in Locale::ALL {
                let url = help.url(HOME, locale);
                assert!(url.is_ascii() && url.starts_with(HOME), "{url}");
                assert_eq!(url.matches('#').count(), 1, "{url}");
            }
        }
    }
}
