// Copyright 2026 Contextual, Inc. https://mesher.sh
// This notice may not be modified or removed.
// SPDX-License-Identifier: Apache-2.0

//! The `mesher:connector/files` imports: files the host keeps and serves
//! at a link, for what a tool makes, such as an image, speech or a video.
//! A tool returns the link, never the bytes: put [`File::url`] in its
//! structured result and [`File::resource_link`] in its content.
//!
//! ```ignore
//! let png: Vec<u8> = decode(&answer.b64_json)?;
//! let file = mesher_sdk::files::put(&png, "image/png")?;
//! // A video behind the API key: the host downloads it, the guest never
//! // holds the bytes.
//! let video = mesher_sdk::files::fetch(
//!     "https://api.example.com/v1/videos/v_1/content",
//!     &[("accept", "video/mp4")],
//!     Some("video/mp4"),
//! )?;
//! ```
//!
//! Each file counts against the profile's file quota until it expires,
//! when the host deletes it. Off wasm (in unit tests) there is no host:
//! both functions fail.

use serde_json::{Value, json};

/// A file the host keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// An absolute, unguessable URL that anyone holding it can download the
    /// file from, without signing in, until it expires.
    pub url: String,
    /// Its media type.
    pub mime: String,
    /// Its size in bytes.
    pub size: u64,
    /// When it expires, in seconds since the Unix epoch.
    pub expires_at: u64,
}

impl File {
    /// An MCP `resource_link` content block pointing at the file, named
    /// `name`, for a tool result's `content`.
    #[must_use]
    pub fn resource_link(&self, name: &str) -> Value {
        json!({
            "type": "resource_link",
            "uri": self.url,
            "name": name,
            "mimeType": self.mime,
            "size": self.size,
        })
    }
}

/// Keeps `bytes` as a file of media type `mime`.
///
/// # Errors
///
/// The profile's file quota is full, the file is larger than the host
/// allows, or the host could not store it.
pub fn put(bytes: &[u8], mime: &str) -> Result<File, String> {
    imp::put(bytes, mime)
}

/// Downloads `url` with a GET carrying `headers` into a file, the way the
/// connector's own requests go: only origins its manifest allows, with the
/// stored credential. The body goes straight to storage, never through the
/// guest's memory, so it may be larger than a response the guest could
/// read. The file's media type is `mime`, else the response's
/// `content-type`.
///
/// # Errors
///
/// As [`put`], or the origin is not allowed, the request failed, or the
/// response was not 2xx (the message holds its status and the start of
/// its body).
pub fn fetch(url: &str, headers: &[(&str, &str)], mime: Option<&str>) -> Result<File, String> {
    imp::fetch(url, headers, mime)
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::File;
    use crate::bindings::mesher::connector::files;
    use crate::bindings::mesher::connector::types::Kv;

    fn file(file: files::File) -> File {
        File {
            url: file.url,
            mime: file.mime,
            size: file.size,
            expires_at: file.expires_at,
        }
    }

    pub(super) fn put(bytes: &[u8], mime: &str) -> Result<File, String> {
        files::put(bytes, mime).map(file)
    }

    pub(super) fn fetch(
        url: &str,
        headers: &[(&str, &str)],
        mime: Option<&str>,
    ) -> Result<File, String> {
        let headers: Vec<Kv> = headers
            .iter()
            .map(|&(key, value)| Kv {
                key: key.to_owned(),
                value: value.to_owned(),
            })
            .collect();
        files::fetch(url, &headers, mime).map(file)
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::File;

    const NO_HOST: &str = "files need the mesher host";

    pub(super) fn put(_: &[u8], _: &str) -> Result<File, String> {
        Err(NO_HOST.into())
    }

    pub(super) fn fetch(_: &str, _: &[(&str, &str)], _: Option<&str>) -> Result<File, String> {
        Err(NO_HOST.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_need_the_host() {
        assert!(put(b"png", "image/png").is_err());
        assert!(fetch("https://a.test/v", &[("accept", "video/mp4")], None).is_err());
    }

    #[test]
    fn links_to_a_file() {
        let file = File {
            url: "https://mesher.test/files/p/f.png".into(),
            mime: "image/png".into(),
            size: 3,
            expires_at: 1_800_000_000,
        };
        assert_eq!(
            file.resource_link("image.png"),
            json!({
                "type": "resource_link",
                "uri": "https://mesher.test/files/p/f.png",
                "name": "image.png",
                "mimeType": "image/png",
                "size": 3,
            })
        );
    }
}
