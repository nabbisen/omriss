//! What the sandbox this program runs in allows (RFC-074 §8.3, §15.3).
//!
//! A Flatpak describes the permissions it was started with in `/.flatpak-info`, a key file; its `[Context]` section
//! holds `shared=` (what it shares with the host: `ipc`, `network`). That file is read, not assumed: a user who gives
//! the Flatpak the network (`flatpak override --share=network`) has remote images that load, and is told no lie.

const FLATPAK_INFO: &str = "/.flatpak-info";

/// Whether this program runs in a sandbox that shares no network. `false` outside Flatpak, and when the file cannot be read.
pub(crate) fn has_no_network() -> bool {
    std::fs::read_to_string(FLATPAK_INFO).is_ok_and(|info| lacks_network(&info))
}

/// Whether the key file `info` (the contents of `/.flatpak-info`) says the application shares no network.
pub(crate) fn lacks_network(info: &str) -> bool {
    let mut in_context = false;
    for line in info.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_context = line == "[Context]";
        } else if in_context && let Some(value) = line.strip_prefix("shared=") {
            return !value.split(';').any(|item| item == "network");
        }
    }
    // A sandbox that names nothing shared shares nothing.
    info.lines().any(|l| l.trim() == "[Application]")
}

#[cfg(test)]
mod tests {
    use super::lacks_network;

    const NONE: &str = "[Application]\nname=io.github.nabbisen.omriss\nruntime=runtime/org.gnome.Platform/x86_64/51\n\n[Context]\nshared=ipc;\nsockets=fallback-x11;wayland;\ndevices=dri;\n";

    #[test]
    fn a_flatpak_that_shares_no_network_lacks_it_and_one_that_shares_it_does_not() {
        assert!(lacks_network(NONE));
        assert!(!lacks_network(
            &NONE.replace("shared=ipc;", "shared=ipc;network;")
        ));
        assert!(!lacks_network(
            &NONE.replace("shared=ipc;", "shared=network;")
        ));
        // A name that only contains the word is not the permission.
        assert!(lacks_network(
            &NONE.replace("shared=ipc;", "shared=ipc;networking;")
        ));
        // Another section's `shared=` is not the Context's.
        assert!(lacks_network(&format!(
            "{NONE}\n[Instance]\nshared=network;\n"
        )));
    }

    #[test]
    fn a_sandbox_that_names_nothing_shared_shares_nothing_and_no_sandbox_is_not_one() {
        assert!(lacks_network(
            "[Application]\nname=x\n[Context]\nsockets=wayland;\n"
        ));
        assert!(lacks_network("[Application]\nname=x\n"));
        assert!(!lacks_network(""));
        assert!(!lacks_network("not a key file"));
    }
}
