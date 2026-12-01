use serde::{Deserialize, Serialize};

#[cfg(target_os = "linux")]
use dbus::Message;
#[cfg(target_os = "linux")]
use dbus::arg::RefArg;
#[cfg(target_os = "linux")]
use dbus::ffidisp::Connection;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaMetadata {
    pub player_name: String,
    /// D-Bus bus name of the player the metadata came from, so follow-up
    /// commands (play/pause/seek) target the exact same player.
    pub player_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: Option<String>,
    pub status: String, // "Playing", "Paused", "Stopped"
    pub position_ms: Option<u64>,
    pub length_ms: Option<u64>,
    pub can_seek: bool,
}

#[cfg(target_os = "linux")]
const MPRIS_PREFIX: &str = "org.mpris.MediaPlayer2.";
#[cfg(target_os = "linux")]
const MPRIS_PATH: &str = "/org/mpris/MediaPlayer2";
#[cfg(target_os = "linux")]
const MPRIS_PLAYER_IFACE: &str = "org.mpris.MediaPlayer2.Player";
#[cfg(target_os = "linux")]
const MPRIS_ROOT_IFACE: &str = "org.mpris.MediaPlayer2";
#[cfg(target_os = "linux")]
const DBUS_TIMEOUT_MS: i32 = 800;

#[cfg(target_os = "linux")]
struct PlayerProps {
    bus: String,
    props: dbus::arg::PropMap,
    root: dbus::arg::PropMap,
}

#[cfg(target_os = "linux")]
fn player_buses(conn: &Connection) -> Vec<String> {
    let message = match Message::new_method_call(
        "org.freedesktop.DBus",
        "/",
        "org.freedesktop.DBus",
        "ListNames",
    ) {
        Ok(message) => message,
        Err(_) => return Vec::new(),
    };
    let reply = match conn.send_with_reply_and_block(message, DBUS_TIMEOUT_MS) {
        Ok(reply) => reply,
        Err(_) => return Vec::new(),
    };
    let names: dbus::arg::Array<'_, &str, _> = match reply.read1() {
        Ok(names) => names,
        Err(_) => return Vec::new(),
    };
    let mut buses: Vec<String> = names
        .filter(|name| name.starts_with(MPRIS_PREFIX))
        .map(str::to_owned)
        .collect();
    buses.sort();
    buses
}

#[cfg(target_os = "linux")]
fn get_all(conn: &Connection, bus: &str, interface: &str) -> Option<dbus::arg::PropMap> {
    let message =
        Message::new_method_call(bus, MPRIS_PATH, "org.freedesktop.DBus.Properties", "GetAll")
            .ok()?
            .append1(interface);
    let reply = conn
        .send_with_reply_and_block(message, DBUS_TIMEOUT_MS)
        .ok()?;
    reply.read1::<dbus::arg::PropMap>().ok()
}

#[cfg(target_os = "linux")]
fn read_players(conn: &Connection) -> Vec<PlayerProps> {
    player_buses(conn)
        .into_iter()
        .filter_map(|bus| {
            let props = get_all(conn, &bus, MPRIS_PLAYER_IFACE)?;
            let root = get_all(conn, &bus, MPRIS_ROOT_IFACE).unwrap_or_default();
            Some(PlayerProps { bus, props, root })
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn prop_str(props: &dbus::arg::PropMap, key: &str) -> Option<String> {
    props
        .get(key)
        .and_then(|value| value.0.as_str())
        .map(str::to_owned)
}

#[cfg(target_os = "linux")]
fn prop_i64(props: &dbus::arg::PropMap, key: &str) -> Option<i64> {
    props.get(key).and_then(|value| value.0.as_i64())
}

#[cfg(target_os = "linux")]
fn prop_bool(props: &dbus::arg::PropMap, key: &str) -> Option<bool> {
    props
        .get(key)
        .and_then(|value| value.0.as_u64())
        .map(|value| value != 0)
}


#[cfg(target_os = "linux")]
fn metadata_value<'a>(metadata: &'a [&'a dyn RefArg], key: &str) -> Option<&'a dyn RefArg> {
    metadata
        .chunks_exact(2)
        .find(|pair| pair[0].as_str() == Some(key))
        .map(|pair| pair[1])
}

#[cfg(target_os = "linux")]
fn metadata_string(metadata: &[&dyn RefArg], key: &str) -> Option<String> {
    metadata_value(metadata, key)
        .and_then(|value| value.as_str())
        .map(str::to_owned)
}

#[cfg(target_os = "linux")]
fn metadata_artists(metadata: &[&dyn RefArg]) -> Option<String> {
    let value = metadata_value(metadata, "xesam:artist")?;
    if let Some(artist) = value.as_str() {
        return Some(artist.to_owned());
    }
    // The value is a variant wrapping the actual array. as_iter() yields that
    // inner array, whose own as_iter() yields the artist strings.
    let array = value.as_iter()?.next()?;
    let artists: Vec<String> = array
        .as_iter()?
        .filter_map(|artist| artist.as_str().map(str::to_owned))
        .collect();
    if artists.is_empty() {
        None
    } else {
        Some(artists.join(", "))
    }
}

#[cfg(target_os = "linux")]
fn metadata_fields(
    props: &dbus::arg::PropMap,
) -> (String, String, String, Option<String>, Option<u64>) {
    let metadata: Vec<&dyn RefArg> = props
        .get("Metadata")
        .and_then(|value| value.0.as_iter())
        .map(|iter| iter.collect())
        .unwrap_or_default();

    let title = metadata_string(&metadata, "xesam:title").unwrap_or_else(|| "Unknown Track".into());
    let artist = metadata_artists(&metadata).unwrap_or_else(|| "Unknown Artist".into());
    let album = metadata_string(&metadata, "xesam:album").unwrap_or_default();
    let art_url = metadata_string(&metadata, "mpris:artUrl");
    let length_ms = metadata_value(&metadata, "mpris:length")
        .and_then(|value| value.as_i64())
        .filter(|length| *length > 0)
        .map(|length| length as u64 / 1_000);

    (title, artist, album, art_url, length_ms)
}

#[cfg(target_os = "linux")]
fn to_metadata(player: &PlayerProps) -> MediaMetadata {
    let identity = prop_str(&player.root, "Identity").unwrap_or_else(|| "Unknown Player".into());
    let status = prop_str(&player.props, "PlaybackStatus").unwrap_or_else(|| "Stopped".into());
    let (title, artist, album, art_url, length_ms) = metadata_fields(&player.props);
    let position_ms = prop_i64(&player.props, "Position")
        .filter(|position| *position >= 0)
        .map(|position| position as u64 / 1_000);

    MediaMetadata {
        player_name: identity,
        player_id: player.bus.clone(),
        title,
        artist,
        album,
        art_url,
        status,
        position_ms,
        length_ms,
        can_seek: prop_bool(&player.props, "CanSeek").unwrap_or(false),
    }
}

#[cfg(target_os = "linux")]
fn has_track(player: &PlayerProps) -> bool {
    player
        .props
        .get("Metadata")
        .and_then(|value| value.0.as_iter())
        .is_some_and(|mut iter| iter.next().is_some())
}

#[cfg(target_os = "linux")]
fn active_player(players: &[PlayerProps]) -> Option<&PlayerProps> {
    players
        .iter()
        .find(|player| prop_str(&player.props, "PlaybackStatus").as_deref() == Some("Playing"))
        .or_else(|| {
            players.iter().find(|player| {
                prop_str(&player.props, "PlaybackStatus").as_deref() == Some("Paused")
            })
        })
        .or_else(|| players.iter().find(|player| has_track(player)))
        .or_else(|| players.first())
}

#[cfg(target_os = "linux")]
pub fn get_active_player_metadata() -> Option<MediaMetadata> {
    let conn = Connection::new_session().ok()?;
    let players = read_players(&conn);
    active_player(&players).map(to_metadata)
}

#[cfg(not(target_os = "linux"))]
pub fn get_active_player_metadata() -> Option<MediaMetadata> {
    None
}

#[cfg(target_os = "linux")]
fn call_player_method(method: &str) -> Result<(), String> {
    let conn = Connection::new_session().map_err(|e| e.to_string())?;
    let players = read_players(&conn);
    let player = active_player(&players).ok_or_else(|| "No media players found".to_string())?;

    let message = Message::new_method_call(&player.bus, MPRIS_PATH, MPRIS_PLAYER_IFACE, method)
        .map_err(|e| e.to_string())?;
    conn.send_with_reply_and_block(message, DBUS_TIMEOUT_MS)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn play_pause() -> Result<(), String> {
    call_player_method("PlayPause")
}

#[cfg(not(target_os = "linux"))]
pub fn play_pause() -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn next() -> Result<(), String> {
    call_player_method("Next")
}

#[cfg(not(target_os = "linux"))]
pub fn next() -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn previous() -> Result<(), String> {
    call_player_method("Previous")
}

#[cfg(not(target_os = "linux"))]
pub fn previous() -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "linux")]
fn player_metadata(props: &dbus::arg::PropMap) -> Vec<&dyn RefArg> {
    props
        .get("Metadata")
        .and_then(|value| value.0.as_iter())
        .map(|iter| iter.collect())
        .unwrap_or_default()
}

/// Seek the active MPRIS player to an absolute position (milliseconds).
#[cfg(target_os = "linux")]
pub fn seek(position_ms: u64) -> Result<(), String> {
    let conn = Connection::new_session().map_err(|e| e.to_string())?;
    let players = read_players(&conn);
    let player = active_player(&players).ok_or_else(|| "No media players found".to_string())?;

    if !prop_bool(&player.props, "CanSeek").unwrap_or(false) {
        return Err("This player does not support seeking (CanSeek = false)".to_string());
    }

    let metadata = player_metadata(&player.props);
    let length_ms = metadata_value(&metadata, "mpris:length")
        .and_then(|value| value.as_i64())
        .filter(|length| *length > 0)
        .map(|length| length as u64 / 1_000);

    // Clamp to the track bounds; MPRIS ignores out-of-range positions.
    let target_ms = match length_ms {
        Some(length) => position_ms.min(length),
        None => position_ms,
    };
    let position_us = (target_ms as i64) * 1_000;

    match metadata_string(&metadata, "mpris:trackid") {
        Some(track_id) => {
            let path = dbus::Path::new(track_id).map_err(|e| e.to_string())?;
            let message = Message::new_method_call(
                &player.bus,
                MPRIS_PATH,
                MPRIS_PLAYER_IFACE,
                "SetPosition",
            )
            .map_err(|e| e.to_string())?
            .append1(path)
            .append1(position_us);
            conn.send_with_reply_and_block(message, DBUS_TIMEOUT_MS)
                .map_err(|e| e.to_string())?;
        }
        None => {
            // Fall back to a relative Seek when the player omits mpris:trackid.
            let current_us = prop_i64(&player.props, "Position").unwrap_or(0);
            let message =
                Message::new_method_call(&player.bus, MPRIS_PATH, MPRIS_PLAYER_IFACE, "Seek")
                    .map_err(|e| e.to_string())?
                    .append1(position_us - current_us);
            conn.send_with_reply_and_block(message, DBUS_TIMEOUT_MS)
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn seek(_position_ms: u64) -> Result<(), String> {
    Ok(())
}
