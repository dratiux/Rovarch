use crate::backend::req_agent::get_json;
use crate::backend::updater::version::Version;
use serde::Deserialize;

const RELEASES_URL: &str = "https://api.github.com/repos/dratiux/Rovarch/releases?per_page=30";
const CORE_TAG_PREFIX: &str = "core-v";
const ARCHIVE_PREFIX: &str = "rosemary-steam-tool-";
const ARCHIVE_SUFFIX: &str = "-x86_64.tar.gz";
const CHECKSUMS_NAME: &str = "SHA256SUMS";

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreRelease {
    pub version: String,
    pub archive_name: String,
    pub archive_url: String,
    pub checksums_url: String,
}

pub fn newest_after(current: &str) -> anyhow::Result<Option<CoreRelease>> {
    let releases: Vec<GithubRelease> = get_json(RELEASES_URL)?;
    Ok(newest_in(releases, current))
}

fn newest_in(releases: Vec<GithubRelease>, current: &str) -> Option<CoreRelease> {
    let current = Version::parse(current)?;

    releases
        .into_iter()
        .filter(|release| {
            !release.draft && !release.prerelease && release.tag_name.starts_with(CORE_TAG_PREFIX)
        })
        .filter_map(|release| {
            let tag_version = release.tag_name.strip_prefix(CORE_TAG_PREFIX)?;
            let version = Version::parse(tag_version).filter(|version| *version > current)?;
            Some((version, release_of(release)?))
        })
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, release)| release)
}

fn release_of(release: GithubRelease) -> Option<CoreRelease> {
    let version = release.tag_name.strip_prefix(CORE_TAG_PREFIX)?.to_owned();
    let checksums_url = release
        .assets
        .iter()
        .find(|asset| asset.name == CHECKSUMS_NAME)?
        .browser_download_url
        .clone();
    let archive = release.assets.into_iter().find(|asset| {
        asset.name.starts_with(ARCHIVE_PREFIX) && asset.name.ends_with(ARCHIVE_SUFFIX)
    })?;

    Some(CoreRelease {
        version,
        archive_name: archive.name,
        archive_url: archive.browser_download_url,
        checksums_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> GithubAsset {
        GithubAsset {
            name: name.to_owned(),
            browser_download_url: format!("https://example/{name}"),
        }
    }

    fn release(tag: &str, prerelease: bool, assets: Vec<GithubAsset>) -> GithubRelease {
        GithubRelease {
            tag_name: tag.to_owned(),
            draft: false,
            prerelease,
            assets,
        }
    }

    fn core_build(version: &str) -> GithubRelease {
        release(
            &format!("{CORE_TAG_PREFIX}v{version}"),
            false,
            vec![
                asset(CHECKSUMS_NAME),
                asset(&format!("rosemary-steam-tool-{version}-x86_64.tar.zst")),
                asset(&format!("rosemary-steam-tool-{version}-x86_64.tar.gz")),
            ],
        )
    }

    #[test]
    fn picks_the_highest_core_build() {
        let releases = vec![
            core_build("0.5.0-rovarch.3"),
            core_build("0.6.0-rovarch.1"),
            core_build("0.5.0-rovarch.10"),
        ];
        let newest = newest_in(releases, "v0.5.0-rovarch.2").unwrap();
        assert_eq!(newest.version, "v0.6.0-rovarch.1");
        assert_eq!(
            newest.archive_name,
            "rosemary-steam-tool-0.6.0-rovarch.1-x86_64.tar.gz"
        );
        assert_eq!(newest.checksums_url, "https://example/SHA256SUMS");
    }

    #[test]
    fn ignores_app_releases_prereleases_and_builds_without_checksums() {
        let app_release = release(
            "v0.6.0",
            false,
            vec![
                asset(CHECKSUMS_NAME),
                asset("Rovarch-v0.6.0-x86_64.AppImage"),
            ],
        );
        let mut prerelease = core_build("0.7.0-rovarch.1");
        prerelease.prerelease = true;
        let unverifiable = release(
            &format!("{CORE_TAG_PREFIX}v0.8.0-rovarch.1"),
            false,
            vec![asset("rosemary-steam-tool-0.8.0-rovarch.1-x86_64.tar.gz")],
        );

        let releases = vec![app_release, prerelease, unverifiable];
        assert_eq!(newest_in(releases, "v0.5.0-rovarch.2"), None);
    }

    #[test]
    fn nothing_newer_means_no_update() {
        let releases = vec![core_build("0.5.0-rovarch.1"), core_build("0.5.0-rovarch.2")];
        assert_eq!(newest_in(releases, "v0.5.0-rovarch.2"), None);
    }
}
