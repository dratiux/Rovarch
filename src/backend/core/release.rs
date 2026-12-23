use crate::backend::req_agent::get_json;
use crate::backend::updater::version::Version;
use serde::Deserialize;

const RELEASES_URL: &str = "https://api.github.com/repos/dratiux/Rovarch/releases?per_page=30";
const ARCHIVE_PREFIX: &str = "rosemary-steam-tool-";
const ARCHIVE_SUFFIX: &str = "-x86_64.tar.gz";
const CHECKSUMS_NAME: &str = "SHA256SUMS";

#[derive(Deserialize)]
struct GithubRelease {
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
        .filter(|release| !release.draft && !release.prerelease)
        .filter_map(release_of)
        .filter(|(version, _)| *version > current)
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, release)| release)
}

fn release_of(release: GithubRelease) -> Option<(Version, CoreRelease)> {
    let archive = release.assets.iter().find(|asset| {
        asset.name.starts_with(ARCHIVE_PREFIX) && asset.name.ends_with(ARCHIVE_SUFFIX)
    })?;
    let archive_version = archive
        .name
        .strip_prefix(ARCHIVE_PREFIX)?
        .strip_suffix(ARCHIVE_SUFFIX)?;
    let version = Version::parse(archive_version)?;
    let checksums_url = release
        .assets
        .iter()
        .find(|asset| asset.name == CHECKSUMS_NAME)?
        .browser_download_url
        .clone();

    Some((
        version,
        CoreRelease {
            version: format!("v{archive_version}"),
            archive_name: archive.name.clone(),
            archive_url: archive.browser_download_url.clone(),
            checksums_url,
        },
    ))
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

    fn release(prerelease: bool, assets: Vec<GithubAsset>) -> GithubRelease {
        GithubRelease {
            draft: false,
            prerelease,
            assets,
        }
    }

    fn app_release(core_version: &str) -> GithubRelease {
        release(
            false,
            vec![
                asset("Rovarch-v0.1.2-x86_64.AppImage"),
                asset(CHECKSUMS_NAME),
                asset(&format!(
                    "rosemary-steam-tool-{core_version}-x86_64.tar.zst"
                )),
                asset(&format!("rosemary-steam-tool-{core_version}-x86_64.tar.gz")),
            ],
        )
    }

    #[test]
    fn picks_the_highest_core_across_app_releases() {
        let releases = vec![
            app_release("0.5.0-rovarch.3"),
            app_release("0.6.0-rovarch.1"),
            app_release("0.5.0-rovarch.10"),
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
    fn ignores_prereleases_and_releases_without_a_core() {
        let app_only = release(
            false,
            vec![
                asset(CHECKSUMS_NAME),
                asset("Rovarch-v0.6.0-x86_64.AppImage"),
            ],
        );
        let prerelease = app_release("0.7.0-rovarch.1");
        let mut prerelease = prerelease;
        prerelease.prerelease = true;
        let unverifiable = release(
            false,
            vec![asset("rosemary-steam-tool-0.8.0-rovarch.1-x86_64.tar.gz")],
        );

        let releases = vec![app_only, prerelease, unverifiable];
        assert_eq!(newest_in(releases, "v0.5.0-rovarch.2"), None);
    }

    #[test]
    fn nothing_newer_means_no_update() {
        let releases = vec![
            app_release("0.5.0-rovarch.1"),
            app_release("0.5.0-rovarch.2"),
        ];
        assert_eq!(newest_in(releases, "v0.5.0-rovarch.2"), None);
    }
}
