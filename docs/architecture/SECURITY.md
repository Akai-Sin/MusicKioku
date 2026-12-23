# Desktop trust boundaries

The public [security policy](../SECURITY.md) governs private reporting and download verification. See [privacy](../legal/PRIVACY.md) for data handling.

| Boundary | Handling |
| --- | --- |
| Service credentials | [Vault](../../src/vault.rs) uses OS credential storage where available. The Unix fallback may store plaintext in an owner-only file (0600). |
| Third-party extensions | Keep cookies, tokens, webview profiles, logs and `storage.json` private. Log-only verification notices do not grant trust to a script. |
| Distribution | Check the repository and [release author](../operations/RELEASE.md#release-author), then compare each package with its matching release manifest. Historical hashes apply only to the recorded build. Redact signed URLs and personal paths. |

## Manual dependency maintenance

During authorized maintenance run `cargo tree --locked` for the relevant target and `cargo audit`. Record database revision, findings and unmaintained packages. Inspect the root lockfile and local patches independently.

GTK3 currently uses the vendored GLib 0.18.5 backport. Follow [NOTICE](../legal/NOTICE.md#gtk-rs-glib-bindings) to compare the original archive and upstream patch with the vendored source. Run `cargo test --locked gtk_variant_string_iteration` on Linux. A registry-only scan can omit the path dependency. Keep the override until a compatible fixed release is verified. Preserve attribution and [license](../../LICENSE).
