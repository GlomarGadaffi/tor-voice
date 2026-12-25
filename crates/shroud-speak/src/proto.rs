//! Application frame types carried in the [`shroud_proto::Frame`] envelope.
//!
//! The frame type table in [`PROTOCOL.md`](../../../PROTOCOL.md) is the authority for these
//! values; a unit test parses that table and fails if this file disagrees with it.
//! `shroud-proto` stays type-agnostic, so the assignments live here.

/// Raw `type` byte values, for building a [`shroud_proto::Frame`] or matching on one.
pub mod frame_type {
    /// Post-handshake greeting; payload is an optional onion address.
    pub const HELLO: u8 = 0x01;
    /// Speaker keyed down; no payload.
    pub const PTT_START: u8 = 0x02;
    /// Speaker keyed up; no payload.
    pub const PTT_STOP: u8 = 0x03;
    /// One Opus frame; only valid between `PTT_START` and `PTT_STOP`.
    pub const AUDIO: u8 = 0x04;
    /// Liveness / RTT probe; payload is a u32 sequence number.
    pub const PING: u8 = 0x05;
    /// Echo of the `PING` sequence number.
    pub const PONG: u8 = 0x06;
    /// Graceful teardown; no payload.
    pub const HANGUP: u8 = 0x07;
    /// Short UTF-8 text.
    pub const MSG: u8 = 0x08;
    /// Relay greeting, server to client only; payload is a u8 version.
    pub const RELAY: u8 = 0x10;
    /// Relay group control.
    pub const GROUP: u8 = 0x11;
}

/// A frame type known to this version of the protocol.
///
/// Variant names match the `name` column in `PROTOCOL.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FrameType {
    /// See [`frame_type::HELLO`].
    Hello = frame_type::HELLO,
    /// See [`frame_type::PTT_START`].
    PttStart = frame_type::PTT_START,
    /// See [`frame_type::PTT_STOP`].
    PttStop = frame_type::PTT_STOP,
    /// See [`frame_type::AUDIO`].
    Audio = frame_type::AUDIO,
    /// See [`frame_type::PING`].
    Ping = frame_type::PING,
    /// See [`frame_type::PONG`].
    Pong = frame_type::PONG,
    /// See [`frame_type::HANGUP`].
    Hangup = frame_type::HANGUP,
    /// See [`frame_type::MSG`].
    Msg = frame_type::MSG,
    /// See [`frame_type::RELAY`].
    Relay = frame_type::RELAY,
    /// See [`frame_type::GROUP`].
    Group = frame_type::GROUP,
}

impl FrameType {
    /// Classify a received `type` byte.
    ///
    /// `None` means the type is unknown. `PROTOCOL.md` requires the receiver to ignore such a
    /// frame and keep the session open, so this is an [`Option`] rather than an error that `?`
    /// could turn into a teardown.
    pub const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            frame_type::HELLO => Some(Self::Hello),
            frame_type::PTT_START => Some(Self::PttStart),
            frame_type::PTT_STOP => Some(Self::PttStop),
            frame_type::AUDIO => Some(Self::Audio),
            frame_type::PING => Some(Self::Ping),
            frame_type::PONG => Some(Self::Pong),
            frame_type::HANGUP => Some(Self::Hangup),
            frame_type::MSG => Some(Self::Msg),
            frame_type::RELAY => Some(Self::Relay),
            frame_type::GROUP => Some(Self::Group),
            _ => None,
        }
    }

    /// The `type` byte for this frame type.
    pub const fn as_byte(self) -> u8 {
        self as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shroud_proto::Frame;

    const PROTOCOL_MD: &str = include_str!("../../../PROTOCOL.md");

    const EXPECTED: [(u8, u8, FrameType); 10] = [
        (0x01, frame_type::HELLO, FrameType::Hello),
        (0x02, frame_type::PTT_START, FrameType::PttStart),
        (0x03, frame_type::PTT_STOP, FrameType::PttStop),
        (0x04, frame_type::AUDIO, FrameType::Audio),
        (0x05, frame_type::PING, FrameType::Ping),
        (0x06, frame_type::PONG, FrameType::Pong),
        (0x07, frame_type::HANGUP, FrameType::Hangup),
        (0x08, frame_type::MSG, FrameType::Msg),
        (0x10, frame_type::RELAY, FrameType::Relay),
        (0x11, frame_type::GROUP, FrameType::Group),
    ];

    /// `(type, name)` for every row of the "Frame types" table. Panics on a row it cannot
    /// read, so a reformatted table fails the test instead of being skipped.
    fn documented_types() -> Vec<(u8, String)> {
        PROTOCOL_MD
            .lines()
            .skip_while(|line| *line != "## Frame types")
            .skip(1)
            .take_while(|line| !line.starts_with("## "))
            .filter(|line| line.starts_with('|'))
            .skip(2) // column titles and separator
            .map(|row| {
                let mut cells = row.split('|').skip(1).map(str::trim);
                let byte = cells
                    .next()
                    .and_then(|cell| cell.strip_prefix("0x"))
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok())
                    .unwrap_or_else(|| panic!("bad type cell: {row}"));
                let name = cells
                    .next()
                    .and_then(|cell| cell.strip_prefix('`')?.strip_suffix('`'))
                    .unwrap_or_else(|| panic!("bad name cell: {row}"));
                (byte, name.to_owned())
            })
            .collect()
    }

    #[test]
    fn code_matches_protocol_md_table() {
        let implemented: Vec<(u8, String)> = (0..=u8::MAX)
            .filter_map(FrameType::from_byte)
            .map(|t| (t.as_byte(), format!("{t:?}")))
            .collect();
        assert_eq!(implemented, documented_types());
    }

    #[test]
    fn every_value_round_trips() {
        for (value, constant, frame_type) in EXPECTED {
            assert_eq!(constant, value, "{frame_type:?}");
            assert_eq!(frame_type.as_byte(), value, "{frame_type:?}");
            assert_eq!(FrameType::from_byte(value), Some(frame_type));
        }
    }

    #[test]
    fn every_other_byte_is_unknown() {
        let mut unknown = 0;
        for byte in 0..=u8::MAX {
            if EXPECTED.iter().all(|(value, ..)| *value != byte) {
                assert_eq!(FrameType::from_byte(byte), None, "0x{byte:02x}");
                unknown += 1;
            }
        }
        assert_eq!(unknown, 256 - EXPECTED.len());
    }

    #[test]
    fn unknown_frame_can_be_skipped_in_a_stream() {
        let mut stream = Vec::new();
        for byte in [0x02, 0x7F, 0x07] {
            Frame::new(byte, vec![byte])
                .encode_into(&mut stream)
                .expect("encode");
        }

        let mut seen = Vec::new();
        let mut rest = stream.as_slice();
        while !rest.is_empty() {
            let (frame, consumed) = Frame::decode(rest).expect("decode");
            seen.extend(FrameType::from_byte(frame.frame_type));
            rest = &rest[consumed..];
        }
        assert_eq!(seen, [FrameType::PttStart, FrameType::Hangup]);
    }
}
