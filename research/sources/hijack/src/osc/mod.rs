pub mod client;
pub mod encode;
pub mod godot_client;
pub mod godot_cue_builder;
pub mod godot_reply;
pub mod ipad_client;
pub mod ipad_encode;
pub mod ipad_parse;
pub mod ipad_values;
pub mod monitor_server;
pub mod parse;
pub mod qlab_client;
pub mod qlab_cue_builder;
pub mod qlab_reply;
pub mod trigger_listener;

// ─── Shared OSC address constants ───────────────────────────────────

/// OSC address that triggers a snapshot recall on the daemon. The Phase D
/// QLab "Create Trigger Cue" feature embeds this in a network cue's
/// customString; the Phase E trigger listener parses incoming OSC for it.
/// Defining the constant once here keeps the two sides in lockstep.
pub const SNAPSHOT_RECALL_ADDR: &str = "/snapshot/recall";

/// Variant that bypasses the snapshot's exclusion scope (only meaningful for
/// `SnapshotKind::ApplyOnRecall` snapshots — see `SnapshotEngine::recall`).
pub const SNAPSHOT_RECALL_FULL_ADDR: &str = "/snapshot/recall_full";

/// The app's own root when it talks to Go.dot: it declares itself in Go.dot
/// as the device `/s21`, its OSCQuery description lives at `GET /s21`, and
/// the trigger listener takes every trigger address under it as well as
/// bare (`/s21/cue/go` and `/cue/go` both fire GO), so cues made in Go.dot
/// and in QLab both reach it.
pub const S21_ROOT: &str = "/s21";

/// `path` without a leading [`S21_ROOT`]: `/s21/cue/go` → `/cue/go`. A path
/// not under the root (`/cue/go`, `/s21x/go`, `/s21` itself) comes back as
/// it is.
pub fn strip_s21_root(path: &str) -> &str {
    match path.strip_prefix(S21_ROOT) {
        Some(rest) if rest.starts_with('/') => rest,
        _ => path,
    }
}

// ─── Outbound UDP destinations ──────────────────────────────────────

/// Resolve an operator-typed destination (`127.0.0.1`, `::1`, `localhost`, a
/// host name) to one socket address, IPv4 first. `localhost` resolves to `::1`
/// before `127.0.0.1` on macOS and Windows, and apps such as QLab may listen
/// on IPv4 only, so taking the resolver's first answer sent to the wrong one.
pub async fn resolve_udp_target(host: &str, port: u16) -> std::io::Result<std::net::SocketAddr> {
    let host = host.trim();
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    if host.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "no host given",
        ));
    }
    let addrs: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host, port)).await?.collect();
    addrs
        .iter()
        .find(|a| a.is_ipv4())
        .or_else(|| addrs.first())
        .copied()
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("'{host}' has no address"),
            )
        })
}

/// The local wildcard address to bind for sending to `dest`: an IPv4 socket
/// can't send to an IPv6 address, nor the other way round.
pub fn unspecified_bind_for(dest: &std::net::SocketAddr) -> std::net::SocketAddr {
    if dest.is_ipv6() {
        std::net::SocketAddr::new(std::net::Ipv6Addr::UNSPECIFIED.into(), 0)
    } else {
        std::net::SocketAddr::new(std::net::Ipv4Addr::UNSPECIFIED.into(), 0)
    }
}

// ─── Go.dot's authoring protocol ────────────────────────────────────
//
// The contract is `docs/godot-authoring-protocol-0.1.md` in the Go.dot
// repository. A command `a.b` is addressed `/godot/cmd/a/b`; its answers
// come back to the app's trigger port.

/// `mount.declare s:prefix i:port i:queryPort s:name`: the app becomes a
/// device in Go.dot (contract §3).
pub const GODOT_DECLARE_ADDR: &str = "/godot/cmd/mount/declare";
/// `cue.capture s:where s:target s:id s:name s:number s:notes s:messageIds
/// [s:address s:value]...`: make or update one OSC cue (contract §4).
pub const GODOT_CAPTURE_ADDR: &str = "/godot/cmd/cue/capture";
/// GO: fires the focused list's standby and moves it on.
pub const GODOT_GO_ADDR: &str = "/godot/cmd/go";
/// `cue.fire s:id`: fires a cue, the standby untouched.
pub const GODOT_FIRE_ADDR: &str = "/godot/cmd/cue/fire";
/// `cue.fireNumber s:number`: fires the cue with that number.
pub const GODOT_FIRE_NUMBER_ADDR: &str = "/godot/cmd/cue/fireNumber";
/// `standby.set s:id`: parks the focused list's standby on a cue.
pub const GODOT_STANDBY_SET_ADDR: &str = "/godot/cmd/standby/set";
/// `standby.setNumber s:number`: parks it on the cue with that number.
pub const GODOT_STANDBY_SET_NUMBER_ADDR: &str = "/godot/cmd/standby/setNumber";
/// `run.stopAll`: Esc, everything stops gracefully and footers run.
pub const GODOT_STOP_ALL_ADDR: &str = "/godot/cmd/run/stopAll";
/// `run.killAll`: double Esc, everything is dropped, footers skipped.
pub const GODOT_KILL_ALL_ADDR: &str = "/godot/cmd/run/killAll";
/// Answer to a declare: `,ss id outcome`.
pub const GODOT_DECLARED_ADDR: &str = "/godot/declared";
/// Answer once Go.dot has fetched the description: `,sis id nodeCount problem`.
pub const GODOT_DESCRIBED_ADDR: &str = "/godot/described";
/// Answer to a capture datagram: `,ssss id outcome number name`.
pub const GODOT_CAPTURED_ADDR: &str = "/godot/captured";

// ─── Tolerant OSC decoding ──────────────────────────────────────────

/// Deepest nesting accepted from the network, counting the packet itself,
/// each enclosing bundle and each array level. DiGiCo consoles, QLab and the
/// monitor clients never nest at all; the headroom is for tools that wrap
/// their messages in a bundle or two.
const MAX_OSC_NESTING: usize = 8;

/// Decode a UDP datagram as OSC, refusing anything nested deeper than
/// [`MAX_OSC_NESTING`]. Every listener that decodes untrusted datagrams goes
/// through here (or through [`decode_udp_tolerant`], which does).
pub fn decode_udp_bounded(data: &[u8]) -> Result<rosc::OscPacket, rosc::OscError> {
    if nesting_exceeds_limit(data) {
        return Err(rosc::OscError::BadPacket("OSC nested too deeply"));
    }
    rosc::decoder::decode_udp(data).map(|(_, packet)| packet)
}

/// Whether rosc would build a packet nested deeper than [`MAX_OSC_NESTING`].
///
/// rosc 0.10 recurses once per bundle level with no limit, and although it
/// reads arrays iteratively, the value it returns nests one level per `[`
/// and is dropped recursively. ~2,800 bundle levels or ~30,000 array levels
/// fit in one datagram, far past a 2 MiB tokio worker stack, and a stack
/// overflow aborts the whole process rather than panicking.
///
/// Walks the datagram the way rosc's decoder does, but with an explicit
/// stack instead of recursion. Where the bytes are malformed it stops early
/// and leaves the verdict to rosc; everything rosc could descend into is
/// visited, so the depth found is never less than rosc's.
fn nesting_exceeds_limit(data: &[u8]) -> bool {
    // (start, end, depth) of each packet still to inspect, as offsets into
    // `data`. A bundle element is bounded by its own size prefix.
    let mut pending = vec![(0, data.len(), 1)];
    while let Some((start, end, depth)) = pending.pop() {
        if depth > MAX_OSC_NESTING {
            return true;
        }
        let Some((addr, after_addr)) = osc_string_at(data, start, end) else {
            continue;
        };
        if addr == b"#bundle" {
            // An 8-byte time tag, then elements each prefixed by their size.
            let mut at = after_addr + 8;
            while let Some(size) = data.get(at..at + 4).filter(|_| at + 4 <= end) {
                let size = u32::from_be_bytes([size[0], size[1], size[2], size[3]]) as usize;
                let element = at + 4;
                let Some(element_end) = element.checked_add(size).filter(|&e| e <= end) else {
                    break;
                };
                pending.push((element, element_end, depth + 1));
                at = element_end;
            }
        } else if addr.first() == Some(&b'/') {
            let Some((type_tags, _)) = osc_string_at(data, after_addr, end) else {
                continue;
            };
            // rosc skips the leading ',' and opens one array level per '['.
            let mut arrays = 0;
            for &tag in type_tags.iter().skip(1) {
                match tag {
                    b'[' => {
                        arrays += 1;
                        if depth + arrays > MAX_OSC_NESTING {
                            return true;
                        }
                    }
                    b']' => arrays = arrays.saturating_sub(1),
                    _ => {}
                }
            }
        }
    }
    false
}

/// The null-terminated OSC string starting at `start`, and the offset where
/// the next field begins once the terminator and padding are skipped. As in
/// rosc, padding is counted from the start of the datagram, and a string
/// whose padding runs past `end` is malformed.
fn osc_string_at(data: &[u8], start: usize, end: usize) -> Option<(&[u8], usize)> {
    let field = data.get(start..end)?;
    let len = field.iter().position(|&b| b == 0)?;
    let next = (start + len + 4) & !3;
    (next <= end).then(|| (&field[..len], next))
}

/// Decode a UDP datagram as OSC, tolerating DiGiCo's non-4-byte-aligned
/// packets.
///
/// SD/Quantum consoles (and the S21's iPad link in places) emit OSC whose
/// total length is not a multiple of 4 — strict decoders reject those
/// outright. When the standard decode fails on an unaligned datagram, retry
/// once with zero-padding up to the next 4-byte boundary (padding bytes are
/// exactly what a conformant encoder would have appended). Bare-path DiGiCo
/// query packets (path + NUL, no type tag) are NOT handled here — callers
/// keep their existing `parse_digico_packet` / `parse_bare_path` fallbacks.
pub fn decode_udp_tolerant(data: &[u8]) -> Option<rosc::OscPacket> {
    match decode_udp_bounded(data) {
        Ok(packet) => Some(packet),
        Err(_) if !data.is_empty() && !data.len().is_multiple_of(4) && starts_a_type_tag(data) => {
            let mut padded = data.to_vec();
            padded.resize(data.len().next_multiple_of(4), 0);
            decode_udp_bounded(&padded).ok()
        }
        Err(_) => None,
    }
}

/// Whether `data` looks like a real OSC message rather than a DiGiCo
/// bare-path packet: a conformant message follows the padded address with a
/// type-tag string, which always begins with `,`.
///
/// Without this check the zero-padded retry can *succeed* on a bare path
/// carrying a one-character inline value (`/…/mute\0\0\0"1"`): the decoder
/// reads the stray character as a type tag, yields a message with no
/// arguments, and the caller's `parse_digico_packet` fallback — which would
/// have recovered the value — never runs, silently dropping the update.
fn starts_a_type_tag(data: &[u8]) -> bool {
    let Some(null) = data.iter().position(|&b| b == 0) else {
        return false;
    };
    // The address is null-terminated then padded to a 4-byte boundary; the
    // type-tag string starts immediately after. Same rounding as
    // `ipad_client::parse_digico_packet`.
    let type_tag_start = (null + 4) & !3;
    matches!(data.get(type_tag_start), Some(b','))
}
