# Status contract (v1)

The only interface between the host bridge and the desk unit. It is generic: nothing in it names tallow, so a later tallow adapter is one more sender. Tasks B2, B6, C2, and C3 read this file and nothing else for the format.

## Direction

The host dials the device. The device never opens a connection to the host, because the `tallow-iot` firewall zone admits only DHCP, DNS, and NTP from the device ([`tools/setup_iot_ap.sh`](../../../tools/setup_iot_ap.sh), `ensure_zone_services`). This is the same direction the panel uses to reach a cam.

- Device address: a dnsmasq reservation on `tallow-iot`, `10.87.0.x`, chosen by the user ([U4](user-actions.md#u4-network-and-token)).
- Device port: **8090**, plain HTTP. The network is the isolated sandbox and only the host can reach it.
- Auth: `Authorization: Bearer <desk_token>`. The token is 32 hex characters, the same value in the device's build secret and the host's config. Compare it in constant time. A missing or wrong token gets `401` and the body is not parsed.

## `POST /v1/status`

`Content-Type: application/json`, body at most **1024 bytes**. Every POST is a full snapshot. A missing field means `null`, or `""` for a string. Unknown fields are ignored.

```json
{
  "v": 1,
  "seq": 412,
  "link": "connected",
  "playback": "playing",
  "title": "Teardown",
  "artist": "Some Band",
  "album": "Some Album",
  "position_s": 83,
  "duration_s": 225,
  "volume_pct": null
}
```

| Field | Type | Rules |
| --- | --- | --- |
| `v` | integer | Must be `1`. Any other value is `400`. |
| `seq` | integer, 0 to 4294967295 | Logging only. The device does not order by it, so a host restart that resets it is harmless. |
| `link` | string | `connected`, `disconnected`, `pairing`, or `unknown`. Any other string is read as `unknown`. |
| `playback` | string | `playing`, `paused`, `stopped`, or `unknown`. Any other string is read as `unknown`. |
| `title`, `artist`, `album` | string | ASCII only, at most 96 bytes each. The host transliterates and truncates. The device replaces any byte outside `0x20`–`0x7E` with `?` and truncates again. |
| `position_s`, `duration_s` | integer or null | Seconds, 0 to 86399. Out of range is read as null. |
| `volume_pct` | integer or null | 0 to 100. The v1 host sends null. The field is reserved. |

Replies:

| Code | Body | When |
| --- | --- | --- |
| `200` | `{"ok":true,"seq":412}` | Parsed and stored. It does not say the screen was redrawn. |
| `400` | `{"ok":false,"error":"bad json"}` or `"bad version"` | Not JSON, wrong `v`, or a wrong type for a known field. |
| `401` | `{"ok":false,"error":"auth"}` | Token missing or wrong. |
| `404` | `{"ok":false,"error":"no route"}` | Any other path or method. |
| `413` | `{"ok":false,"error":"too large"}` | Declared or actual body over 1024 bytes. The device reads at most 1025 bytes. |

## `GET /v1/health`

No auth. It answers one line of JSON and nothing the screen shows:

```json
{"v":1,"fw":"0.1.0","up_s":5321,"last_post_age_s":4,"posts":812,"draws_full":3,"draws_partial":41,"heap":187000}
```

`last_post_age_s` is null before the first POST. The host uses this to wait for the device after a reboot.

## Heartbeat and staleness

- The host sends a POST when anything on screen would change, and at least **every 15 seconds** even when nothing did.
- The device marks the host stale after **60 seconds** with no valid POST. It shows `NO HOST` in the status bar once, with one refresh, and does not redraw again until a POST arrives. The first valid POST after that redraws even if it is identical to the last one, which clears `NO HOST`.
- While `playback` is `playing`, the device advances the progress bar from the last `position_s` plus the seconds since that POST. It redraws that bar at most once every **30 seconds**.

## Optional: the events route (phase P5)

Buttons wired to the XIAO cannot push to the host (the firewall rule above). If a later phase wants them on the host, the device keeps a ring of the last 16 events `{"n":7,"button":"play","kind":"short"}` and the host polls this route. Not part of v1. Build it only when [B8](b-firmware.md#b8-local-button-handling-optional) is asked for.

## Host rules

- Reject nothing silently: a non-200 reply is logged with its code.
- On `401`, stop pushing and log once. Do not retry with the same token.
- On a refused or timed-out connection, back off 1, 2, 4, 8, then 15 seconds, and keep trying at 15.
- Timeout per request: 3 seconds.
