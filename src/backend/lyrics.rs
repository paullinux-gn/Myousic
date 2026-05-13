// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use lofty::{
    id3::v2::{Frame, FrameFlags, FrameId, Id3v2Tag, SynchronizedTextFrame},
    prelude::*,
    probe::Probe,
    tag::Tag,
};
use log::error;
use lyrx::Lyrics;
use std::{fs, path::Path};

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
