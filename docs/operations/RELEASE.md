# Desktop release procedure

1. Check [CI](CI_CD.md), the intended main SHA, the [bundled extension pin](BUILD.md) and owner authorization. Merge approval alone does not authorize publication.
2. [Release MusicKioku](../../.github/workflows/release.yml) runs manually on main. The default `publish=false` builds an artifact. Only use `publish=true` for a separately authorized publication. The workflow rebuilds, so verify the resulting artifact independently of the preview.
3. Inspect `BUILD.txt` for both commits. Verify the x64 installer, ZIP contents and checksums. The public set includes Linux deb and tar.gz for x64 and ARM64, one Universal macOS DMG for Intel and Apple Silicon, plus `MusicKioku-Setup.exe`, `MusicKioku-Portable.zip`, `MusicKioku-Source.zip` and `SHA256SUMS.txt`. Keep names version-free.
4. For a published build, confirm the [publisher](../../xtask/src/publish.rs) completed, the stable tag resolves to the intended commit and all nine public assets match the build. Follow [download verification](../SECURITY.md#checking-windows-downloads). An artifact archive digest differs in scope from an individual installer digest.
5. After publication, record the run, commits, verification results and checksums in [progress](../development/PROGRESS.md). Summarize what shipped in the [changelog](../development/CHANGELOG.md). Update [tasks](../development/TASKS.md) and list any unverified manual checks separately. If publication fails, record the failure and inspect the public state before retrying.

Verify the [native package checks](TESTING.md#release-verification) and all eight entries in SHA256SUMS.txt. The [asset list](../../xtask/src/verify.rs) defines the exact public filenames. Keep the ad-hoc signature and missing Apple notarization disclosed. Leave `reuse_windows=false` for normal releases. For the Universal transition only, reuse requires the Release #24 tag target, unchanged Windows inputs and both pinned #23 hashes. The consolidated artifact records that origin in BUILD.txt.

Compare Portable `data/extensions` with embedded `starter_extensions`. Verify both IDs, versions and all four file digests against the [bundle baseline](../../scripts/default-extensions.json). Check the application and bundle commits in the artifact before recording publication.

The Ubuntu publication job builds the [Rust publisher](../../xtask/src/publish.rs) with its own lockfile before passing the workflow token to the publication step. Publication requires an explicit dispatch on `main` in `Akai-Sin/MusicKioku`, a matching checkout and a verified release artifact. The publisher checks the uploaded digests before moving the tag with a lease. For local checks use [read-only verification](TESTING.md#release-verification).

## Release author

Before dispatching a publication, check the [stable release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku). The author must be `Akai-Sin` (GitHub user ID `199075679`). Check the release author separately from the workflow actor and asset uploader.

The publisher updates the existing release in place. It requires the stable tag and the current `main` commit. If `main` advances before publication, review the new revision and rebuild before retrying. It verifies the author before uploading, after upload and after finalization. A missing release, draft or different author stops publication. A build-only run remains available.

If creation or replacement is necessary, obtain explicit publication approval and use the signed-in `Akai-Sin` account on GitHub. Preserve the intended tag and verified files. For replacement, stage and verify the draft, notes and all nine digests before removing the old release. Keep the Git tag. Publish as Latest and verify the author, commit and download links. Do not create a replacement with the Actions bot.

## Comparing a release with main

Use the commit in `BUILD.txt` to identify the build. Compare it with the tag and the source ZIP for that publication. The stable tag moves when a new build ships. For earlier releases, use the commit recorded in [progress](../development/PROGRESS.md) or the [release archive](../STATUS.md).

The source ZIP captures the repository at build time. A later README gallery refresh or publisher change on `main` does not modify the existing ZIP. Results recorded after publication appear in later commits on `main`. Compare the changed paths before concluding that an application update is missing. Documentation-only follow-up commits leave the published binaries unchanged.

## Verifying a branding update

Compare the icon resources in both Windows executables with the [default ICO](../../assets/icon/icon.ico) at 16, 24, 32, 48, 64, 128 and 256 px. Check the [English](../../README.md) and [Vietnamese](../readme/README_vi.md) README images in the source ZIP. Record binary checks separately from [visual checks](TESTING.md#manual-windows-checks).

## Public description

Keep the introduction and the Features, Downloads, Installation and License sections on first publication, updates and retries. Omit the “What’s new” section and comparison links. Use the [Downloads table](#downloads) verbatim, including the labels Exe, Zip, Deb, Tar.gz and Universal Dmg. The four rows cover seven application packages. Keep 📦 before the source link and 🛡️ before the checksum link below the table. The [publisher](../../xtask/src/publish.rs) regenerates the 🎶 introduction, Downloads and Installation (🪟, 🐧, 🍎 and 💡). It retains existing Features and License text, including custom wording. For a new release the defaults include six feature icons and a ⚖️ license credit. Keep the four section headings plain so the publisher can identify them. Check that all nine downloads work and the attribution link points to [NOTICE.md](../legal/NOTICE.md). Keep build references in [progress](../development/PROGRESS.md).

The publisher retires the four #24 Mac assets only after verifying the new tag, notes and public digests. It checks the old IDs and hashes before removal and rejects unexpected files. Verify that the final set contains one `MusicKioku-macOS.dmg` and no architecture-specific Mac downloads.

## Downloads

| Platform | Processor | Install | Portable |
| --- | --- | --- | --- |
| Windows | x64 | [Exe](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Setup.exe) | [Zip](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Portable.zip) |
| Linux | x64 | [Deb](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku_amd64.deb) | [Tar.gz](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Portable-linux-x86_64.tar.gz) |
| Linux | ARM64 | [Deb](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku_arm64.deb) | [Tar.gz](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Portable-linux-aarch64.tar.gz) |
| macOS | Apple Silicon & Intel | [Universal Dmg](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-macOS.dmg) | — |

📦 [Source code](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Source.zip) · 🛡️ [SHA-256 checksums](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/SHA256SUMS.txt)

## Recovery and rollback

If a publication stops, pause further writes. Compare the live release ID, author, draft status, tag target and each public digest against the matching [archive](../STATUS.md) and original Actions artifact. Identify missing or partial uploads. Preserve evidence and check the [publisher safeguards](#release-author) before any retry. A moving tag alone cannot identify an older build.

**Unverified recovery scenarios.** For a local rollback, use a verified historical binary and its matching pre-upgrade profile in the [isolated drill](TESTING.md#profile-recovery-drill). For public recovery, present the exact intended commit, assets, hashes and differences to the owner. Obtain explicit permission for publication and any tag or replacement operation. The publisher requires current main. Do not force an old tag or bypass that check. If a code revert is needed, follow the normal reviewed branch process, then build and verify the approved revision. Recheck all public downloads, author, tag and checksums before reporting recovery.
