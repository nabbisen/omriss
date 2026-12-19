# The icons on the buttons

These are the **Fluent UI System Icons**, *Regular* style, 20 px, of Microsoft Corporation, under the MIT licence
(`LICENSE`, the upstream file as it is). RFC-080 §5.4a chose the set; RFC-089 §9.3.1's rule applies to it: **what is in
the binary is covered by `THIRD-PARTY-LICENSES.md`**, and `scripts/third-party-notices.sh` checks that it is.

- Source: <https://github.com/microsoft/fluentui-system-icons>, commit `acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331`,
  `assets/<Name>/SVG/ic_fluent_<name>_20_regular.svg`. Each file here is that file, byte for byte.
- Only the icons the application draws are here. `SHA256SUMS` holds the hash of each file and of `LICENSE`; the notices
  script fails if a file changed, if a file is here that the notices do not list, or if one is listed that is not here.
- Which icon stands for which command is **one table**, `crates/ui/src/interface/icons.rs`, and its tests.
- To add one: take the file from the commit above (or move the pin, and compare all of them again), add it to the
  table, run `sha256sum *.svg LICENSE > SHA256SUMS` here, add its name to `about.hbs`, and run
  `scripts/third-party-notices.sh`.
