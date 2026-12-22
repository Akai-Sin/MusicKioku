# Copyright and attribution

MusicKioku is a modified work based on [vtungo7/ytm-rs-lossless](https://github.com/vtungo7/ytm-rs-lossless), which is derived from [grapedjuice/ytm-rs](https://github.com/grapedjuice/ytm-rs). Copyright and credit remain with the respective authors and contributors.

MusicKioku development and modifications began on 10 December 2026. The initial source snapshot is based on upstream commit `b4d5f2680cfa8a6bcc3ece96da8418d88b28fc70`.

The project is distributed under [GPL-3.0-only](../../LICENSE). Existing copyright and license notices in source files and bundled dependencies remain unchanged.

## gtk-rs GLib bindings

[vendor/glib](../../vendor/glib) contains the [glib 0.18.5 crate](https://crates.io/crates/glib/0.18.5)
from the gtk-rs contributors, with its [MIT license](../../vendor/glib/LICENSE) and
[copyright notice](../../vendor/glib/COPYRIGHT). The original archive has SHA-256
`233daaf6e83ae6a12a52055f568f9d7cf4671dabb78ff9560ab6da230ce00ee5`.

The only change is [gtk-rs-core #1343](https://github.com/gtk-rs/gtk-rs-core/commit/b5a4071e439bef2b5eea76c3aa25e5ae84839e34)
in `src/variant_iter.rs`, also backported as patch 0007 in
[Debian rust-glib-0.18 0.18.5-7](https://sources.debian.org/patches/rust-glib-0.18/0.18.5-7/).
To reproduce it, unpack the verified crate into `vendor/glib` without its top-level
directory and apply the upstream commit's patch with `git apply --directory=vendor`.
Remove the override when the Linux GTK stack accepts a release with the fix.
