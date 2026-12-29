// The relevant issue:
// https://github.com/sile/hls_m3u8/issues/89
use std::convert::TryFrom;

use hls_m3u8::MediaPlaylist;
use hls_m3u8::tags::ExtInf;

#[test]
fn overflowing_extinf_duration_returns_error() {
    let playlist = concat!(
        "#EXTM3U\n",
        "#EXT-X-TARGETDURATION:10\n",
        "#EXT-X-VERSION:3\n",
        "#EXTINF:111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111.1,\n",
        "http://media.example.com/first.ts\n",
        "#EXTINF:9.009,\n",
        "http://media.example.com/second.ts\n",
        "#EXTINF:3.003,\n",
        "http://media.example.com/third.ts\n",
        "#EXT-X-ENDLIST"
    );

    assert!(MediaPlaylist::try_from(playlist).is_err());
}

#[test]
fn invalid_extinf_durations_return_error() {
    assert!(ExtInf::try_from("#EXTINF:inf").is_err());
    assert!(ExtInf::try_from("#EXTINF:NaN").is_err());
    assert!(ExtInf::try_from("#EXTINF:-1").is_err());
}
