# Windows release procedure

1. Check [CI](CI_CD.md), the intended main SHA, the [bundled extension pin](BUILD.md) and owner authorization. Merge approval alone does not authorize publication.
2. [Release MusicKioku](../../.github/workflows/release.yml) runs manually on main. The default `publish=false` builds an artifact. Only use `publish=true` for a separately authorized publication. The workflow rebuilds, so verify the resulting artifact independently of the preview.
3. Inspect `BUILD.txt` for both commits. Verify the x64 installer, ZIP contents and checksums. The public set is `MusicKioku-Setup.exe`, `MusicKioku-Portable.zip`, `MusicKioku-Source.zip` and `SHA256SUMS.txt`. Keep names version-free.
4. Confirm the [publisher](../../scripts/publish-release.py) completed, the stable tag resolves to the intended commit and all four public assets match the build. Follow [download verification](../SECURITY.md#checking-windows-downloads). An artifact archive digest differs in scope from an individual installer digest.
5. Record the run, SHAs, package verification and manual coverage in [progress](../development/PROGRESS.md) and update the [changelog](../development/CHANGELOG.md) after publication. If publication fails, record the failure and inspect the public state before any retry.

## Verifying a branding update

Compare the icon resources in both Windows executables with the [default ICO](../../assets/icon/icon.ico) at 16, 24, 32, 48, 64, 128 and 256 px. Check the [English](../../README.md) and [Vietnamese](../readme/README_vi.md) README images in the source ZIP. Record binary checks separately from [visual checks](TESTING.md#manual-windows-checks).

## Public description

Keep the introduction and the Features, Downloads, Installation and License sections on first publication, updates and retries. Omit the “What’s new” section and comparison links. Check that all four downloads work and the attribution link points to [NOTICE.md](../legal/NOTICE.md). Keep build references in [progress](../development/PROGRESS.md).
