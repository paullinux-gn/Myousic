// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use lofty::{prelude::*, tag::Tag};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::backend::cover_cache::CoverCache;

const MUSICBRAINZ: &str = "https://musicbrainz.org/ws/2/release";
const COVER_ART_ARCHIVE: &str = "https://coverartarchive.org";
const USER_AGENT: &str = concat!(
    "Myouzic/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/paullinux-gn/Myouzic)"
);
type LookupResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

static HTTP: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .user_agent(USER_AGENT)
        .timeout_global(Some(Duration::from_secs(12)))
        .build()
        .into()
});
static LAST_SEARCH: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Clone, Debug)]
pub struct CoverQuery {
    pub cache_id: String,
    release_id: Option<String>,
    release_group_id: Option<String>,
    album: String,
    artist: String,
    year: Option<u16>,
}

impl CoverQuery {
    pub fn from_tag(tag: &Tag) -> Option<Self> {
        let release_id = tag
            .get_string(ItemKey::MusicBrainzReleaseId)
            .and_then(valid_mbid);
        let release_group_id = tag
            .get_string(ItemKey::MusicBrainzReleaseGroupId)
            .and_then(valid_mbid);
        let album = tag
            .album()
            .map(|album| album.trim().to_owned())
            .unwrap_or_default();
        let artist = [ItemKey::AlbumArtist, ItemKey::TrackArtist]
            .into_iter()
            .filter_map(|key| tag.get_string(key))
            .map(str::trim)
            .find(|value| !value.is_empty())
            .unwrap_or_default()
            .to_owned();
        if release_id.is_none()
            && release_group_id.is_none()
            && (album.is_empty() || artist.is_empty())
        {
            return None;
        }
        let year = tag
            .get_string(ItemKey::ReleaseDate)
            .and_then(|date| date.split('-').next()?.parse().ok())
            .or_else(|| tag.date().map(|date| date.year));
        let key = release_id
            .as_ref()
            .or(release_group_id.as_ref())
            .cloned()
            .unwrap_or_else(|| {
                format!(
                    "{}\0{}\0{:?}",
                    normalized(&artist),
                    normalized(&album),
                    year
                )
            });
        let hash = Sha256::digest(key.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();

        Some(Self {
            cache_id: format!("online-{hash}"),
            release_id,
            release_group_id,
            album,
            artist,
            year,
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Release {
    id: String,
    title: String,
    #[serde(default)]
    date: Option<String>,
    #[serde(default)]
    country: Option<String>,
    #[serde(default)]
    disambiguation: String,
    #[serde(default)]
    score: u32,
    #[serde(default)]
    artist_credit: Vec<ArtistCredit>,
    release_group: Option<ReleaseGroup>,
}

#[derive(Clone, Debug, Deserialize)]
struct ArtistCredit {
    name: String,
    #[serde(default)]
    joinphrase: String,
}

#[derive(Clone, Debug, Deserialize)]
struct ReleaseGroup {
    id: String,
}

impl Release {
    fn artist(&self) -> String {
        self.artist_credit
            .iter()
            .map(|credit| format!("{}{}", credit.name, credit.joinphrase))
            .collect()
    }

    fn exact_match(&self, query: &CoverQuery) -> bool {
        self.score == 100
            && normalized(&self.title) == normalized(&query.album)
            && normalized(&self.artist()) == normalized(&query.artist)
            && query.year.is_none_or(|year| self.year() == Some(year))
    }

    fn year(&self) -> Option<u16> {
        self.date.as_deref()?.split('-').next()?.parse().ok()
    }

    pub fn description(&self) -> String {
        let artist = self.artist();
        [
            self.title.as_str(),
            &artist,
            self.date.as_deref().unwrap_or_default(),
            self.country.as_deref().unwrap_or_default(),
            &self.disambiguation,
        ]
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
    }
}

#[derive(Debug)]
pub enum SearchResult {
    Saved,
    Choices(Vec<Release>),
    Missing,
}

pub fn find(query: &CoverQuery, automatic: bool) -> LookupResult<SearchResult> {
    if query.release_id.is_some() || query.release_group_id.is_some() {
        return save_cover(
            query,
            query.release_id.as_deref(),
            query.release_group_id.as_deref(),
        );
    }

    #[derive(Deserialize)]
    struct Search {
        releases: Vec<Release>,
    }

    let search = format!(
        "release:\"{}\" AND artistname:\"{}\"",
        escape(&query.album),
        escape(&query.artist)
    );
    let bytes = {
        let mut last_search = LAST_SEARCH.lock().expect("cover search lock");
        if let Some(last) = *last_search {
            std::thread::sleep(Duration::from_secs(1).saturating_sub(last.elapsed()));
        }
        *last_search = Some(Instant::now());
        HTTP.get(MUSICBRAINZ)
            .query("fmt", "json")
            .query("limit", "25")
            .query("query", &search)
            .call()?
            .body_mut()
            .with_config()
            .limit(2 * 1024 * 1024)
            .read_to_vec()?
    };
    let mut releases = serde_json::from_slice::<Search>(&bytes)?.releases;
    releases.retain(|release| valid_mbid(&release.id).is_some());
    releases.sort_by_key(|release| {
        (
            !release.exact_match(query),
            query.year.is_some() && release.year() != query.year,
            std::cmp::Reverse(release.score),
        )
    });

    if automatic {
        let mut matches = releases.iter().filter(|release| release.exact_match(query));
        return match (matches.next(), matches.next()) {
            (Some(release), None) => download(query, release),
            _ => Ok(SearchResult::Missing),
        };
    }

    match releases.len() {
        0 => Ok(SearchResult::Missing),
        1 if releases[0].exact_match(query) => download(query, &releases[0]),
        _ => {
            releases.truncate(5);
            Ok(SearchResult::Choices(releases))
        }
    }
}

pub fn download(query: &CoverQuery, release: &Release) -> LookupResult<SearchResult> {
    save_cover(
        query,
        Some(&release.id),
        release
            .release_group
            .as_ref()
            .map(|group| group.id.as_str()),
    )
}

fn save_cover(
    query: &CoverQuery,
    release_id: Option<&str>,
    group_id: Option<&str>,
) -> LookupResult<SearchResult> {
    for (kind, id) in [("release", release_id), ("release-group", group_id)] {
        let Some(id) = id.and_then(valid_mbid) else {
            continue;
        };
        let url = format!("{COVER_ART_ARCHIVE}/{kind}/{id}/front-500");
        let mut response = match HTTP.get(&url).call() {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(404)) => continue,
            Err(error) => return Err(error.into()),
        };
        let bytes = response
            .body_mut()
            .with_config()
            .limit(8 * 1024 * 1024)
            .read_to_vec()?;
        CoverCache::save_online(&query.cache_id, &bytes)?;
        return Ok(SearchResult::Saved);
    }
    Ok(SearchResult::Missing)
}

fn valid_mbid(id: &str) -> Option<String> {
    (id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        }))
    .then(|| id.to_ascii_lowercase())
}

fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use lofty::tag::TagType;

    #[test]
    fn album_artist_and_year_determine_an_exact_match() {
        let mut tag = Tag::new(TagType::VorbisComments);
        tag.set_album("Example Album".to_owned());
        tag.set_artist("Track Artist".to_owned());
        tag.insert_text(ItemKey::AlbumArtist, "Album Artist".to_owned());
        tag.insert_text(ItemKey::ReleaseDate, "2004-10-19".to_owned());
        let query = CoverQuery::from_tag(&tag).unwrap();
        let mut release: Release = serde_json::from_str(
            r#"{
            "id": "76df3287-6cda-33eb-8e9a-044b5e15ffdd",
            "title": "Example Album",
            "score": 100,
            "date": "2004-10",
            "artist-credit": [{"name": "Album Artist"}]
        }"#,
        )
        .unwrap();
        assert!(release.exact_match(&query));
        release.date = Some("2005".to_owned());
        assert!(!release.exact_match(&query));
    }
}
