//! The application's ID (RFC-074 §21.2.2): the one name omriss has, on Linux, for what asks the program who it is.
//!
//! WebKitGTK (the 4.1 API wry uses) names the sandbox it starts its web process in from the **default application's
//! ID**, and Flatpak's portal accepts only the Flatpak ID. Without an application, WebKit names it from a hash of the
//! executable's path, the portal refuses ("doesn't match app id"), and the web process aborts. With the sandbox on
//! (`WEBKIT_FORCE_SANDBOX=1`, the Flatpak manifest's one line) and this ID, the page joins the accessible tree (G5).
//!
//! What it is, and is not:
//!
//! - a [`gio::Application`] with [`gio::ApplicationFlags::NON_UNIQUE`], made the default one before the event loop is
//!   built (`tao` makes its own, with no ID, and does not replace the default);
//! - **never registered**: it does not touch D-Bus, and nothing makes the process unique. `tao`'s `with_app_id` does:
//!   a second launch is then passed to the first instance, which panics and loses an unsaved document (RFC-074 §21.3);
//! - kept alive by the caller for the whole process: `g_application_set_default` takes no reference.

/// The ID: the Flatpak's, the MetaInfo's `<id>` and the desktop file's name (a test holds the three together).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) const APPLICATION_ID: &str = "io.github.nabbisen.omriss";

/// Makes the application that carries [`APPLICATION_ID`] the default one, and returns it: the caller keeps it until the
/// process ends.
#[cfg(target_os = "linux")]
#[must_use = "the application must live as long as the process: g_application_set_default takes no reference"]
pub(crate) fn claim() -> gio::Application {
    use gio::prelude::ApplicationExt;
    let application =
        gio::Application::new(Some(APPLICATION_ID), gio::ApplicationFlags::NON_UNIQUE);
    application.set_default();
    application
}

#[cfg(test)]
mod tests {
    use super::APPLICATION_ID;
    use std::path::PathBuf;

    fn repository_file(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The ID is the MetaInfo's `<id>`, its launchable, the desktop file's name and the Flatpak manifest's `app-id`: the
    /// portal compares the sandbox's name with the Flatpak ID, and Flathub with the MetaInfo.
    #[test]
    fn the_id_is_the_flatpaks_the_metainfos_and_the_desktop_files() {
        let metainfo = repository_file(&format!("packaging/linux/{APPLICATION_ID}.metainfo.xml"));
        assert!(
            metainfo.contains(&format!("<id>{APPLICATION_ID}</id>")),
            "MetaInfo <id>"
        );
        assert!(
            metainfo.contains(&format!(
                "<launchable type=\"desktop-id\">{APPLICATION_ID}.desktop</launchable>"
            )),
            "MetaInfo launchable"
        );
        // The desktop file is read by its name: it exists only if the name is the ID.
        let desktop = repository_file(&format!("packaging/linux/{APPLICATION_ID}.desktop"));
        assert!(desktop.contains("[Desktop Entry]"));
        let manifest = repository_file(&format!("packaging/flatpak/{APPLICATION_ID}.yaml"));
        assert!(
            manifest
                .lines()
                .any(|l| l == format!("app-id: {APPLICATION_ID}")),
            "the manifest's app-id"
        );
    }

    /// A valid ID for GLib, so `gio::Application::new` does not refuse it.
    #[test]
    fn the_id_is_one_glib_accepts() {
        assert!(gio_id_is_valid(APPLICATION_ID));
    }

    // The rule of g_application_id_is_valid, stated here so the test needs no GLib on any host: at least two dot-separated
    // elements, each of letters, digits, '-' and '_' and none starting with a digit; at most 255 bytes.
    fn gio_id_is_valid(id: &str) -> bool {
        let elements: Vec<&str> = id.split('.').collect();
        id.len() <= 255
            && elements.len() >= 2
            && elements.iter().all(|e| {
                !e.is_empty()
                    && !e.starts_with(|c: char| c.is_ascii_digit())
                    && e.chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            })
    }

    /// The application made default is the one WebKit will ask, with the ID, and it does not make a second launch a
    /// request to the first (`NON_UNIQUE`): the flag is read back, not assumed.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_default_application_carries_the_id_and_is_not_unique() {
        use gio::prelude::ApplicationExt;
        // GLib makes the first application of a process its default by itself: one made earlier (as `tao`'s would be) must
        // not stay it.
        let earlier = gio::Application::new(
            Some("org.example.Earlier"),
            gio::ApplicationFlags::NON_UNIQUE,
        );
        assert_eq!(
            gio::Application::default().as_ref(),
            Some(&earlier),
            "the first application is the default"
        );
        let kept = super::claim();
        let default = gio::Application::default().expect("a default application");
        assert_eq!(default.application_id().as_deref(), Some(APPLICATION_ID));
        assert!(default.flags().contains(gio::ApplicationFlags::NON_UNIQUE));
        assert!(
            !default.is_registered(),
            "it is never registered: it does not touch D-Bus"
        );
        drop((kept, earlier));
    }
}
