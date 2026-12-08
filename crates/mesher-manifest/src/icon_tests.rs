// Copyright 2026 Contextual, Inc. https://mesher.sh
// This notice may not be modified or removed.
// SPDX-License-Identifier: Apache-2.0

use base64::engine::general_purpose::STANDARD;

use super::*;

/// One PNG chunk with its length and CRC.
fn chunk(kind: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    out.extend_from_slice(&kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&png::crc32(&[&kind, data]).to_be_bytes());
    out
}

fn ihdr(width: u32, height: u32, depth: u8, color: u8, interlace: u8) -> Vec<u8> {
    let mut data = width.to_be_bytes().to_vec();
    data.extend_from_slice(&height.to_be_bytes());
    data.extend_from_slice(&[depth, color, 0, 0, interlace]);
    chunk(*b"IHDR", &data)
}

/// A PNG made of `chunks` after the signature.
fn png_of(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for chunk in chunks {
        out.extend_from_slice(chunk);
    }
    out
}

/// A `width`x`height` RGBA PNG with `extra` chunks before its pixels.
fn png(width: u32, height: u32, extra: &[Vec<u8>]) -> Vec<u8> {
    let mut chunks = vec![ihdr(width, height, 8, 6, 0)];
    chunks.extend_from_slice(extra);
    chunks.push(chunk(*b"IDAT", b"pixels"));
    chunks.push(chunk(*b"IEND", b""));
    png_of(&chunks)
}

fn png_error(bytes: &[u8]) -> String {
    check_icon(PNG_MIME_TYPE, bytes).unwrap_err().to_string()
}

const SIMPLE_ICON: &str = r##"<svg role="img" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><title>Anthropic</title><path fill="#191919" d="M17.3 3.5h-3.6L20.3 20.4H24Z"/></svg>"##;

fn svg(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 24 24">{body}</svg>"#
    )
}

fn svg_error(text: &str) -> String {
    check_icon(SVG_MIME_TYPE, text.as_bytes())
        .unwrap_err()
        .to_string()
}

#[test]
fn crc32_is_the_png_one() {
    assert_eq!(png::crc32(&[b"1234", b"56789"]), 0xCBF4_3926);
    assert_eq!(png::crc32(&[]), 0);
}

#[test]
fn a_clean_png_passes() {
    let drawing = [
        b"PLTE", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"pHYs", b"bKGD", b"sBIT",
    ]
    .map(|kind| chunk(*kind, b"abc"));
    assert_eq!(
        check_icon("image/PNG", &png(96, 48, &drawing)),
        Ok(IconFormat::Png {
            width: 96,
            height: 48
        })
    );
    for (width, height) in [(16, 16), (1024, 1024)] {
        assert!(check_icon(PNG_MIME_TYPE, &png(width, height, &[])).is_ok());
    }
    for (depth, color) in [(1, 0), (16, 0), (8, 2), (4, 3), (16, 4), (16, 6)] {
        let bytes = png_of(&[
            ihdr(32, 32, depth, color, 1),
            chunk(*b"IDAT", b""),
            chunk(*b"IEND", b""),
        ]);
        assert!(check_icon(PNG_MIME_TYPE, &bytes).is_ok(), "{depth} {color}");
    }
}

#[test]
fn a_png_with_hidden_data_is_refused() {
    for kind in [
        b"tEXt", b"zTXt", b"iTXt", b"eXIf", b"iCCP", b"acTL", b"fcTL", b"zzZZ",
    ] {
        let message = png_error(&png(32, 32, &[chunk(*kind, b"hello")]));
        let name = String::from_utf8_lossy(kind);
        assert!(message.contains(&format!("a {name} chunk")), "{message}");
    }
    let mut polyglot = png(32, 32, &[]);
    polyglot.extend_from_slice(b"<script>alert(1)</script>");
    assert_eq!(png_error(&polyglot), "a PNG may hold nothing after IEND");
    let bad_palette = png(32, 32, &[chunk(*b"PLTE", b"ab")]);
    assert!(png_error(&bad_palette).contains("a PLTE chunk"));
    let big_palette = png(32, 32, &[chunk(*b"PLTE", &[0; 771])]);
    assert!(png_error(&big_palette).contains("a PLTE chunk"));
}

#[test]
fn a_broken_png_is_refused() {
    assert_eq!(png_error(b"GIF89a"), "not a PNG: its signature is wrong");
    let idat_first = png_of(&[chunk(*b"IDAT", b""), chunk(*b"IEND", b"")]);
    assert_eq!(
        png_error(&idat_first),
        "a PNG must start with its IHDR chunk"
    );
    let no_pixels = png_of(&[ihdr(32, 32, 8, 6, 0), chunk(*b"IEND", b"")]);
    assert_eq!(png_error(&no_pixels), "a PNG needs an IDAT chunk");
    let no_end = png_of(&[ihdr(32, 32, 8, 6, 0), chunk(*b"IDAT", b"")]);
    assert_eq!(png_error(&no_end), "a PNG chunk is cut short");
    let mut cut = png(32, 32, &[]);
    cut.truncate(cut.len() - 2);
    assert_eq!(png_error(&cut), "a PNG chunk is cut short");
    let mut huge = png_of(&[ihdr(32, 32, 8, 6, 0)]);
    huge.extend_from_slice(&[0xff, 0xff, 0xff, 0xff, b'I', b'D', b'A', b'T']);
    assert_eq!(png_error(&huge), "a PNG chunk is cut short");
    let mut bad_crc = png(32, 32, &[]);
    let at = bad_crc.len() - 13;
    bad_crc[at] ^= 1;
    assert_eq!(png_error(&bad_crc), "the PNG chunk IDAT has a wrong CRC");
}

#[test]
fn a_png_header_is_checked() {
    let malformed = "the PNG IHDR chunk is malformed";
    let header = |chunk: Vec<u8>| png_error(&png_of(&[chunk, chunk_end()]));
    assert_eq!(header(chunk(*b"IHDR", &[0; 12])), malformed);
    for (depth, color, interlace) in [(3, 0, 0), (4, 2, 0), (16, 3, 0), (8, 5, 0), (8, 6, 2)] {
        assert_eq!(header(ihdr(32, 32, depth, color, interlace)), malformed);
    }
    let mut compressed = ihdr(32, 32, 8, 6, 0)[8..21].to_vec();
    compressed[10] = 1;
    assert_eq!(header(chunk(*b"IHDR", &compressed)), malformed);
    for (width, height) in [(15, 32), (32, 1025), (0, 0)] {
        assert_eq!(
            header(ihdr(width, height, 8, 6, 0)),
            format!("a PNG icon must be 16 to 1024 pixels a side, not {width}x{height}")
        );
    }
}

fn chunk_end() -> Vec<u8> {
    chunk(*b"IEND", b"")
}

#[test]
fn a_plain_svg_passes() {
    assert_eq!(
        check_icon("image/svg+xml; charset=utf-8", SIMPLE_ICON.as_bytes()),
        Ok(IconFormat::Svg)
    );
    let rich = svg(concat!(
        r#"<!-- a comment --><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">"#,
        r##"<stop offset="0" stop-color="#fff"/></linearGradient>"##,
        r#"<clipPath id="c"><rect width="24" height="24" rx="4"/></clipPath>"#,
        r#"<symbol id="s"><circle cx="12" cy="12" r="4"/></symbol></defs>"#,
        r#"<g clip-path="url(#c)" style="fill: url('#g'); opacity: .5">"#,
        r##"<use href="#s"/><use xlink:href="#s" x="2"/><text x="1" y="20">Ab<tspan>c</tspan></text>"##,
        r#"<polygon points="0,0 1,1 2,0"/><desc>An icon</desc></g>"#,
    ));
    assert_eq!(
        check_icon(SVG_MIME_TYPE, rich.as_bytes()),
        Ok(IconFormat::Svg)
    );
}

#[test]
fn an_svg_that_runs_or_loads_anything_is_refused() {
    let cases = [
        (svg("<script>alert(1)</script>"), "may not use <script>"),
        (
            svg(r#"<foreignObject><div xmlns="http://www.w3.org/1999/xhtml"/></foreignObject>"#),
            "may not use <foreignObject>",
        ),
        (svg("<style>path{fill:red}</style>"), "may not use <style>"),
        (svg(r##"<image href="#a"/>"##), "may not use <image>"),
        (svg(r##"<a href="#a"/>"##), "may not use <a>"),
        (
            svg(r#"<animate attributeName="x"/>"#),
            "may not use <animate>",
        ),
        (
            svg(r#"<path onclick="alert(1)" d="M0 0"/>"#),
            "the attribute onclick (on <path>)",
        ),
        (
            svg(r#"<use href="https://evil.example/x.svg#a"/>"#),
            "href must point to an #id inside it",
        ),
        (
            svg(r#"<use xlink:href="javascript:alert(1)"/>"#),
            "href must point",
        ),
        (svg(r##"<use href="#"/>"##), "href must point"),
        (svg(r##"<use href="#a b"/>"##), "href must point"),
        (
            svg(r#"<path fill="url(https://evil.example/f)" d="M0 0"/>"#),
            "fill may use url() only for an #id inside it",
        ),
        (
            svg(r#"<g style="background: URL( 'http://x' )"/>"#),
            "style may use url() only",
        ),
        (
            svg(r#"<g style="@import 'x.css'"/>"#),
            r#"style may not contain "@import""#,
        ),
        (
            svg(r#"<g style="x: expression (alert(1))"/>"#),
            "expression(",
        ),
        (
            svg(r#"<g style="fill: u\72l(x)"/>"#),
            r#"may not contain "\\""#,
        ),
        (
            svg(r#"<g class="java&#10;script:x"/>"#),
            r#"class may not contain "javascript:""#,
        ),
        (svg(r#"<g class="data:text/html,x"/>"#), r#""data:""#),
        (
            svg(r#"<path xmlns:inkscape="urn:i" inkscape:label="x" d="M0 0"/>"#),
            "the attribute label",
        ),
        (
            svg(r#"<sodipodi:namedview xmlns:sodipodi="urn:s"/>"#),
            "may not use <namedview>",
        ),
        (svg(r#"<g xml:space="preserve"/>"#), "the attribute space"),
        (svg("<g>hello</g>"), "text only in <text>"),
        (svg("<?php echo 1 ?>"), "processing instructions"),
        (
            r#"<html xmlns="http://www.w3.org/2000/svg"/>"#.to_owned(),
            "root must be <svg",
        ),
        ("<svg/>".to_owned(), "root must be <svg"),
        (
            r#"<!DOCTYPE svg [<!ENTITY x "y">]><svg xmlns="http://www.w3.org/2000/svg">&x;</svg>"#
                .to_owned(),
            "not a plain XML SVG",
        ),
        ("<svg".to_owned(), "not a plain XML SVG"),
        (svg(&"<g/>".repeat(5000)), "not a plain XML SVG"),
    ];
    for (text, expected) in cases {
        let message = svg_error(&text);
        assert!(message.contains(expected), "{text}: {message}");
    }
    let latin1 = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><title>\xe9</title></svg>";
    assert_eq!(
        check_icon(SVG_MIME_TYPE, latin1).unwrap_err().to_string(),
        "an SVG icon must be UTF-8"
    );
}

#[test]
fn the_allowlists_are_sorted_for_binary_search() {
    assert!(svg::ELEMENTS.is_sorted());
    assert!(svg::ATTRIBUTES.is_sorted());
}

#[test]
fn only_png_and_svg_of_a_bounded_size_pass() {
    assert_eq!(
        check_icon("image/jpeg", b"x").unwrap_err().to_string(),
        r#"an icon must be image/png or image/svg+xml, not "image/jpeg""#
    );
    let big = vec![b' '; ICON_MAX_BYTES + 1];
    assert_eq!(
        check_icon(SVG_MIME_TYPE, &big).unwrap_err().to_string(),
        "an icon may have at most 64 KiB"
    );
}

#[test]
fn formats_name_their_mime_type() {
    assert_eq!(IconFormat::Svg.mime_type(), "image/svg+xml");
    let png = IconFormat::Png {
        width: 1,
        height: 1,
    };
    assert_eq!(png.mime_type(), "image/png");
    let err: Box<dyn std::error::Error> = Box::new(InvalidIcon::new("x"));
    assert_eq!(err.to_string(), "x");
}

#[test]
fn mime_essence_drops_parameters_and_case() {
    assert_eq!(
        mime_essence(" Image/SVG+XML ; charset=utf-8"),
        "image/svg+xml"
    );
    assert_eq!(mime_essence(""), "");
}

#[test]
fn data_uris_decode() {
    let png = png(32, 32, &[]);
    let base64 = format!("data:image/png;base64,{}", STANDARD.encode(&png));
    assert_eq!(
        decode_data_uri(&base64),
        Ok(DataUri {
            mime_type: "image/png".into(),
            bytes: png.clone()
        })
    );
    let spaced = format!(
        "DATA:Image/PNG;charset=x;BASE64,{}",
        STANDARD.encode(&png).replace('A', "A\n")
    );
    assert_eq!(decode_data_uri(&spaced).unwrap().bytes, png);
    let unpadded = decode_data_uri("data:image/svg+xml;base64,PHN2Zy8").unwrap();
    assert_eq!(unpadded.bytes, b"<svg/");
    let percent = decode_data_uri("data:image/svg+xml,%3Csvg%2F%3E").unwrap();
    assert_eq!(percent.bytes, b"<svg/>");
    assert_eq!(decode_data_uri("data:,").unwrap().mime_type, "");
}

#[test]
fn bad_data_uris_are_refused() {
    let error = |src: &str| decode_data_uri(src).unwrap_err().to_string();
    assert_eq!(error("https://example.com/i.png"), "not a data: URI");
    assert_eq!(error("dat"), "not a data: URI");
    assert_eq!(
        error("data:image/png;base64"),
        "a data: URI needs a comma before its data"
    );
    assert!(error("data:image/png;base64,***").starts_with("its base64 does not decode"));
    let long = format!("data:image/svg+xml,{}", "a".repeat(ICON_MAX_BYTES * 3 + 1));
    assert_eq!(error(&long), "an icon may have at most 64 KiB");
    let decoded = format!(
        "data:image/svg+xml,{}",
        "%20".repeat(ICON_MAX_BYTES / 3 + 1)
    );
    assert!(decode_data_uri(&decoded).is_ok());
    let over = format!("data:image/svg+xml,{}", "a".repeat(ICON_MAX_BYTES + 1));
    assert_eq!(error(&over), "an icon may have at most 64 KiB");
}

#[test]
fn data_icons_are_decoded_and_checked() {
    let src = format!("data:image/svg+xml;base64,{}", STANDARD.encode(SIMPLE_ICON));
    assert_eq!(
        check_data_icon(&src, Some("image/svg+xml")).unwrap(),
        (
            IconFormat::Svg,
            DataUri {
                mime_type: SVG_MIME_TYPE.into(),
                bytes: SIMPLE_ICON.as_bytes().to_vec()
            }
        )
    );
    assert!(check_data_icon(&src, None).is_ok());
    assert_eq!(
        check_data_icon(&src, Some("image/png"))
            .unwrap_err()
            .to_string(),
        r#"mimeType "image/png" is not the data: URI's "image/svg+xml""#
    );
    assert!(
        check_data_icon("data:image/svg+xml,<svg/>", None)
            .unwrap_err()
            .to_string()
            .contains("root must be")
    );
    assert_eq!(
        check_data_icon("x", None).unwrap_err().to_string(),
        "not a data: URI"
    );
}
