// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::glib;
use lofty::{
    id3::v2::{Frame, FrameFlags, FrameId, Id3v2Tag, SynchronizedTextFrame},
    prelude::*,
    probe::Probe,
    tag::Tag,
};
use log::error;
use lyrx::Lyrics;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

// Try to find lyrics in the same folder with song
fn lyrics_in_folder(path: &Path) -> Option<String> {
    let lrc_path = path.with_extension("lrc");
    let txt_path = path.with_extension("txt");
    if lrc_path.exists() {
        fs::read_to_string(&lrc_path).ok()
    } else if txt_path.exists() {
        fs::read_to_string(&txt_path).ok()
    } else {
        None
    }
}

// Try to find lyrics in the id3v2 tag
pub fn get_id3v2_lyrics(path: &Path, tag: &Tag) -> Vec<(Option<f64>, String)> {
    let lyrics: Option<String> = lyrics_in_folder(path);

    fn get_unsync_lyrics(tag: &Tag) -> Vec<(Option<f64>, String)> {
        let raw_lyrics = tag.get_string(ItemKey::UnsyncLyrics).map(|s| s.to_string());
        if let Some(raw_lyrics) = raw_lyrics
            && !raw_lyrics.is_empty()
        {
            get_lyrics(raw_lyrics)
        } else {
            vec![]
        }
    }

    if let Some(lyrics) = lyrics
        && !lyrics.is_empty()
    {
        return get_lyrics(lyrics);
    } else {
        // Here no need to parse an MpegFile manually. Probe just more reliable.
        // See: https://github.com/tranxuanthang/lrcget/issues/339
        // Use unwrap(); because the file was read successfully earlier
        let file_probe = Probe::open(path).unwrap();
        let mut file = file_probe.guess_file_type().unwrap().read().unwrap();
        // If primary tag is None, return unsync lyrics
        let Some(primary_tag) = file.remove(file.primary_tag_type()) else {
            return get_unsync_lyrics(tag);
        };
        let id3v2: Id3v2Tag = primary_tag.into();
        if let Some(frame) = id3v2.get(&FrameId::new("SYLT").unwrap()) {
            match frame {
                Frame::Binary(binary_frame) => {
                    let data = &binary_frame.data;
                    let mut sylt_frame: Option<SynchronizedTextFrame> = None;

                    match SynchronizedTextFrame::parse(data, FrameFlags::default()) {
                        Ok(synchronized_text_frame) => sylt_frame = Some(synchronized_text_frame),
                        Err(e) => error!("Failed to parse SynchronizedTextFrame {:?}", e),
                    }

                    if let Some(sylt_frame) = sylt_frame {
                        let return_lyrics: Vec<(Option<f64>, String)> = sylt_frame
                            .content
                            .into_iter()
                            .map(|(timestamp, text)| {
                                let seconds = timestamp as f64 / 1000.0;
                                (Some(seconds), text.trim().to_string())
                            })
                            .collect();
                        return return_lyrics;
                    } else {
                        return get_unsync_lyrics(tag);
                    }
                }
                _ => {
                    return get_unsync_lyrics(tag);
                }
            }
        }
    }
    get_unsync_lyrics(tag)
}

// Try to find lyrics in the general tags
pub fn get_raw_lyrics(path: &Path, tag: &Tag) -> Option<String> {
    let lyrics = lyrics_in_folder(path);

    if lyrics.is_none() {
        if let Some(lyrics) = tag.get_string(ItemKey::Lyrics).map(|s| s.to_string()) {
            return Some(lyrics);
        } else {
            return tag.get_string(ItemKey::UnsyncLyrics).map(|s| s.to_string());
        }
    }
    lyrics
}

pub fn get_lyrics(raw: String) -> Vec<(Option<f64>, String)> {
    let lyrics = Lyrics::from_str(&raw).ok();
    if let Some(lyrics) = lyrics {
        return lyrics.to_vec();
    }
    vec![]
}

pub fn strip_timecodes(lyrics: &[(Option<f64>, String)], raw: &str) -> String {
    if lyrics.is_empty() {
        return raw.to_string();
    }
    let has_timecodes = lyrics.iter().any(|(ts, _)| ts.is_some());

    if !has_timecodes {
        return raw.to_string();
    }

    lyrics
        .iter()
        .map(|(_, text)| text.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub type LyricLines = Vec<(Option<f64>, String)>;

pub fn active_lyric_index(
    times: impl Iterator<Item = Option<f64>>,
    position: f64,
) -> Option<usize> {
    times
        .enumerate()
        .filter_map(|(index, time)| {
            time.filter(|time| *time <= position)
                .map(|time| (index, time))
        })
        .max_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(index, _)| index)
}

fn online_cache_path(title: &str, artist: &str, album: &str, duration: u64) -> PathBuf {
    let identity = format!("{title}\0{artist}\0{album}\0{duration}");
    let key: String = Sha256::digest(identity)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    glib::user_cache_dir()
        .join(crate::APP_ID)
        .join("lyrics")
        .join(key)
}

pub fn cached_online(title: &str, artist: &str, album: &str, duration: u64) -> Option<LyricLines> {
    let path = online_cache_path(title, artist, album, duration);
    if let Ok(raw) = fs::read_to_string(path.with_extension("lrc")) {
        let lines = get_lyrics(raw);
        if lines
            .iter()
            .any(|(time, text)| time.is_some() && !text.trim().is_empty())
        {
            return Some(lines);
        }
    }
    plain_lines(&fs::read_to_string(path.with_extension("txt")).ok()?)
}

fn save_online(path: &Path, lines: &LyricLines) -> Result<(), Box<dyn std::error::Error>> {
    let timed = lines.iter().any(|(time, _)| time.is_some());
    let extension = if timed { "lrc" } else { "txt" };
    let mut text = String::new();
    for (time, line) in lines {
        if let Some(time) = time {
            let centiseconds = (time * 100.0).round() as u64;
            use std::fmt::Write as _;
            write!(
                text,
                "[{:02}:{:02}.{:02}]",
                centiseconds / 6000,
                (centiseconds / 100) % 60,
                centiseconds % 100
            )?;
        }
        text.push_str(line);
        text.push('\n');
    }
    fs::create_dir_all(path.parent().expect("lyrics cache directory"))?;
    glib::file_set_contents(path.with_extension(extension), text.as_bytes())?;
    Ok(())
}

type LookupResult = Result<Option<LyricLines>, Box<dyn std::error::Error + Send + Sync>>;

pub async fn fetch_online(title: &str, artist: &str, album: &str, duration: u64) -> LookupResult {
    if let Some(lines) = cached_online(title, artist, album, duration) {
        return Ok(Some(lines));
    }

    let mut providers = relm4::tokio::task::JoinSet::new();
    for lookup in [
        lookup_lrclib as fn(&str, &str, &str, u64) -> LookupResult,
        lookup_netease,
    ] {
        let (title, artist, album) = (title.to_owned(), artist.to_owned(), album.to_owned());
        providers.spawn_blocking(move || lookup(&title, &artist, &album, duration));
    }

    let mut result = None;
    let mut provider_error = None;
    while let Some(response) = providers.join_next().await {
        match response? {
            Ok(Some(lines)) if lines.iter().any(|(time, _)| time.is_some()) => {
                result = Some(lines);
                break;
            }
            Ok(Some(lines)) => {
                result.get_or_insert(lines);
            }
            Ok(None) => {}
            Err(error) => provider_error = Some(error),
        }
    }

    if result.is_none() && !artist.is_empty() {
        let (title, artist) = (title.to_owned(), artist.to_owned());
        result = relm4::tokio::task::spawn_blocking(move || {
            fetch_lyrics_ovh(lyrics_agent(), &title, &artist)
        })
        .await??;
    }
    if result.is_none()
        && let Some(error) = provider_error
    {
        return Err(error);
    }
    if let Some(lines) = &result
        && let Err(error) = save_online(&online_cache_path(title, artist, album, duration), lines)
    {
        log::warn!("Could not cache lyrics: {error}");
    }
    Ok(result)
}

fn lookup_lrclib(
    title: &str,
    artist: &str,
    album: &str,
    duration: u64,
) -> Result<Option<LyricLines>, Box<dyn std::error::Error + Send + Sync>> {
    let title = title.trim();
    let artist = artist.trim();
    let agent = lyrics_agent();
    let mut plain = None;

    // Try LRCLIB's recording lookup before falling back to catalog searches.
    if duration > 0 && !title.is_empty() && !artist.is_empty() {
        let response = agent
            .get("https://lrclib.net/api/get")
            .query("track_name", title)
            .query("artist_name", artist)
            .query("duration", duration.to_string())
            .call();
        match response {
            Ok(response) => match read_response(response) {
                Ok(record) => {
                    if let Some(lines) = best_lyrics(vec![record], title, artist, album, duration) {
                        if lines.iter().any(|(time, _)| time.is_some()) {
                            return Ok(Some(lines));
                        }
                        plain = Some(lines);
                    }
                }
                Err(error) => log::debug!("LRCLIB exact result could not be read: {error}"),
            },
            Err(ureq::Error::StatusCode(404)) => {}
            Err(error) => log::debug!("LRCLIB exact lookup failed: {error}"),
        }
    }

    let mut queries = Vec::new();
    if !artist.is_empty() {
        queries.push(
            agent
                .get("https://lrclib.net/api/search")
                .query("track_name", title)
                .query("artist_name", artist),
        );
        queries.push(
            agent
                .get("https://lrclib.net/api/search")
                .query("q", format!("{title} {artist}")),
        );
    }
    if duration > 0 {
        queries.push(
            agent
                .get("https://lrclib.net/api/search")
                .query("track_name", title),
        );
    }
    let mut search_error = None;
    let mut search_succeeded = false;
    for query in queries {
        match query.call().map_err(Into::into).and_then(read_response) {
            Ok(records) => {
                search_succeeded = true;
                if let Some(lines) = best_lyrics(records, title, artist, album, duration) {
                    if lines.iter().any(|(time, _)| time.is_some()) {
                        return Ok(Some(lines));
                    }
                    plain.get_or_insert(lines);
                }
            }
            Err(error) => search_error = Some(error),
        }
    }

    match (plain, search_error) {
        (None, Some(error)) if !search_succeeded => Err(error),
        (result, _) => Ok(result),
    }
}

fn lookup_netease(title: &str, artist: &str, album: &str, duration: u64) -> LookupResult {
    use serde_json::Value;

    let agent = lyrics_agent();
    let response: Value = read_response(
        agent
            .get("https://music.163.com/api/search/get")
            .query("s", format!("{artist} {title}"))
            .query("type", "1")
            .query("limit", "8")
            .call()?,
    )?;
    let records = response["result"]["songs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|song| {
            Some(OnlineLyrics {
                id: Some(song["id"].as_u64()?),
                track_name: song["name"].as_str()?.to_owned(),
                artist_name: song["artists"]
                    .as_array()?
                    .iter()
                    .filter_map(|artist| artist["name"].as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                album_name: song["album"]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                duration: song["duration"].as_f64().unwrap_or_default() / 1000.0,
                instrumental: false,
                synced_lyrics: None,
                plain_lyrics: None,
            })
        })
        .collect();
    for mut record in ranked_lyrics(records, title, artist, album, duration)
        .into_iter()
        .take(2)
    {
        let Some(id) = record.id else { continue };
        let response = agent
            .get("https://music.163.com/api/song/lyric")
            .query("id", id.to_string())
            .query("lv", "-1")
            .call();
        let body: Value = match response.map_err(Into::into).and_then(read_response) {
            Ok(body) => body,
            Err(error) => {
                log::debug!("NetEase lyric lookup failed: {error}");
                continue;
            }
        };
        record.synced_lyrics = body["lrc"]["lyric"].as_str().map(str::to_owned);
        if let Some(lines) = record.into_lines_for_duration(duration) {
            return Ok(Some(lines));
        }
    }
    Ok(None)
}

fn lyrics_agent() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .user_agent(concat!(
                "Myouzic/",
                env!("CARGO_PKG_VERSION"),
                " (https://github.com/paullinux-gn/Myouzic)"
            ))
            .timeout_global(Some(std::time::Duration::from_secs(12)))
            .build()
            .into()
    })
}

fn fetch_lyrics_ovh(
    agent: &ureq::Agent,
    title: &str,
    artist: &str,
) -> Result<Option<LyricLines>, Box<dyn std::error::Error + Send + Sync>> {
    #[derive(serde::Deserialize)]
    struct Response {
        lyrics: String,
    }

    let artist = glib::Uri::escape_string(artist, None, false);
    let title = glib::Uri::escape_string(title, None, false);
    let url = format!("https://api.lyrics.ovh/v1/{artist}/{title}");
    match agent.get(&url).call() {
        Ok(response) => {
            let response: Response = read_response(response)?;
            Ok(plain_lines(&response.lyrics))
        }
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn plain_lines(text: &str) -> Option<LyricLines> {
    let lines: LyricLines = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| (None, line.to_owned()))
        .collect();
    (!lines.is_empty()).then_some(lines)
}

fn best_lyrics(
    records: Vec<OnlineLyrics>,
    title: &str,
    artist: &str,
    album: &str,
    duration: u64,
) -> Option<LyricLines> {
    ranked_lyrics(records, title, artist, album, duration)
        .into_iter()
        .find_map(|record| record.into_lines_for_duration(duration))
}

fn ranked_lyrics(
    mut records: Vec<OnlineLyrics>,
    title: &str,
    artist: &str,
    album: &str,
    duration: u64,
) -> Vec<OnlineLyrics> {
    let (title, album) = (normalized(title), normalized(album));
    let full_artist = normalized(artist);
    let credits = artist_credits(artist);
    let difference = |record: &OnlineLyrics| (record.duration - duration as f64).abs();
    let album_matches =
        |record: &OnlineLyrics| !album.is_empty() && normalized(&record.album_name) == album;
    let credit_rank = |record: &OnlineLyrics| {
        if !full_artist.is_empty() && normalized(&record.artist_name) == full_artist {
            0
        } else if artist_credits(&record.artist_name)
            .iter()
            .any(|credit| credits.contains(credit))
        {
            1
        } else {
            2
        }
    };
    records.retain(|record| {
        if record.instrumental || title.is_empty() || normalized(&record.track_name) != title {
            return false;
        }
        let close_duration = duration > 0 && record.duration > 0.0 && difference(record) <= 3.0;
        match credit_rank(record) {
            0 => true,
            1 => close_duration,
            _ => close_duration && (album_matches(record) || difference(record) <= 1.0),
        }
    });
    records.sort_by(|left, right| {
        (difference(left) > 3.0)
            .cmp(&(difference(right) > 3.0))
            .then_with(|| credit_rank(left).cmp(&credit_rank(right)))
            .then_with(|| album_matches(right).cmp(&album_matches(left)))
            .then_with(|| difference(left).total_cmp(&difference(right)))
    });
    records
}

fn artist_credits(artist: &str) -> Vec<String> {
    let mut artist = artist.to_lowercase();
    for separator in [
        " featuring ",
        " feat. ",
        " feat ",
        " ft. ",
        " ft ",
        " with ",
    ] {
        artist = artist.replace(separator, ";");
    }
    artist
        .split([';', ',', '&'])
        .map(normalized)
        .filter(|credit| !credit.is_empty())
        .collect()
}

fn read_response<T: serde::de::DeserializeOwned>(
    mut response: ureq::http::Response<ureq::Body>,
) -> Result<T, Box<dyn std::error::Error + Send + Sync>> {
    let bytes = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_vec()?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn normalized(value: &str) -> String {
    glib::normalize(value, glib::NormalizeMode::All)
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct OnlineLyrics {
    id: Option<u64>,
    track_name: String,
    artist_name: String,
    album_name: String,
    duration: f64,
    instrumental: bool,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}

impl OnlineLyrics {
    fn into_lines_for_duration(self, duration: u64) -> Option<LyricLines> {
        let close = duration > 0 && (self.duration - duration as f64).abs() <= 3.0;
        self.into_lines(close)
    }

    fn into_lines(self, allow_sync: bool) -> Option<LyricLines> {
        if self.instrumental {
            return None;
        }
        let synced = self.synced_lyrics.map(get_lyrics).filter(|lines| {
            lines
                .iter()
                .any(|(time, text)| time.is_some() && !text.trim().is_empty())
        });
        if allow_sync && synced.is_some() {
            return synced;
        }
        let plain = self.plain_lyrics.as_deref().and_then(plain_lines);
        plain.or_else(|| {
            synced.map(|lines| lines.into_iter().map(|(_, text)| (None, text)).collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{OnlineLyrics, active_lyric_index, best_lyrics};

    fn result(artist: &str, album: &str, duration: f64, text: &str) -> OnlineLyrics {
        OnlineLyrics {
            id: None,
            track_name: "The Song".into(),
            artist_name: artist.into(),
            album_name: album.into(),
            duration,
            instrumental: false,
            synced_lyrics: Some(format!("[00:05.00]{text}")),
            plain_lyrics: None,
        }
    }

    #[test]
    fn lyric_cues_follow_fractional_playback_positions_and_seeks() {
        let cues = [Some(1.2), Some(1.8), None, Some(4.5)];
        for (position, expected) in [
            (1.0, None),
            (1.3, Some(0)),
            (1.8, Some(1)),
            (3.0, Some(1)),
            (4.6, Some(3)),
            (1.5, Some(0)),
        ] {
            assert_eq!(active_lyric_index(cues.into_iter(), position), expected);
        }
    }

    #[test]
    fn matches_cinza_with_or_without_the_artist_diacritic() {
        let mut record = result("Ão", "Malandra", 213.0, "Synchronized result");
        record.track_name = "Cinza".into();
        let lines = best_lyrics(vec![record], "Cinza", "Ao", "", 216);
        assert_eq!(lines.unwrap()[0], (Some(5.0), "Synchronized result".into()));
    }

    #[test]
    fn matches_a_shared_artist_credit_for_the_same_recording() {
        let lines = best_lyrics(
            vec![result(
                "Guest & Main Artist",
                "Album",
                182.0,
                "Shared credit",
            )],
            "The Song",
            "Main Artist feat. Guest",
            "Album",
            180,
        );
        assert_eq!(lines.unwrap()[0], (Some(5.0), "Shared credit".into()));
    }

    #[test]
    fn different_credit_requires_a_close_recording_match() {
        assert!(
            best_lyrics(
                vec![result("Other Artist", "Other Album", 183.0, "Wrong song")],
                "The Song",
                "Main Artist",
                "Album",
                180,
            )
            .is_none()
        );

        let lines = best_lyrics(
            vec![result("Different Credit", "Album", 182.0, "Same recording")],
            "The Song",
            "Main Artist",
            "Album",
            180,
        );
        assert_eq!(lines.unwrap()[0], (Some(5.0), "Same recording".into()));
    }

    #[test]
    fn prefers_exact_credit_to_a_duration_only_match() {
        let lines = best_lyrics(
            vec![
                result("Other Artist", "Other Album", 180.0, "Weak match"),
                result("Main Artist", "Album", 182.0, "Exact credit"),
            ],
            "The Song",
            "Main Artist",
            "Album",
            180,
        );
        assert_eq!(lines.unwrap()[0].1, "Exact credit");
    }
}
