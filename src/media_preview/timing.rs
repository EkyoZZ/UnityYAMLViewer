//! Timestamps travel beside raw frames; frame rate is never the playback clock.
use super::*;

#[derive(Debug, PartialEq)]
pub(super) struct Stamp { pub ordinal: usize, pub seconds: f64 }

pub(super) fn parse(line: &str) -> Option<Result<Stamp, String>> {
    if !line.contains("[showinfo@playback @") || !line.contains(" n:") { return None; }
    let field = |key: &str| line.split_once(key).and_then(|(_, tail)| tail.split_whitespace().next());
    Some((|| {
        let ordinal = field(" n:").and_then(|s| s.parse::<usize>().ok()).ok_or("Invalid video frame ordinal")?;
        let seconds = field(" pts_time:").and_then(|s| s.parse::<f64>().ok()).filter(|s| s.is_finite()).ok_or("Video frame has no valid presentation timestamp")?;
        Ok(Stamp { ordinal, seconds })
    })())
}

pub(super) fn next(receiver: &mpsc::Receiver<Result<Stamp, String>>, control: &Control, ordinal: usize) -> Result<Stamp, String> {
    // showinfo runs before the frame is written to stdout. Once a complete raw
    // frame has arrived, its stamp must already be in transit; do not hang if a
    // component version fails to emit it. Never substitute average frame rate.
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if control.stop.load(Ordering::Relaxed) { return Err("Cancelled".into()); }
        match receiver.recv_timeout(Duration::from_millis(20)) {
            Ok(stamp) => {
                let stamp = stamp?;
                if stamp.ordinal != ordinal { return Err("Video frame/timestamp sequence mismatch".into()); }
                return Ok(stamp);
            }
            Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() < deadline => {},
            Err(_) => return Err("Video presentation timestamp unavailable".into()),
        }
    }
}

pub(super) fn frame_index(times: Option<&[f64]>, timestamp: f64, fallback: usize) -> usize {
    times.filter(|times| !times.is_empty()).map_or(fallback, |times|
        times.partition_point(|time| *time <= timestamp + 0.00001).saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_pts_preserves_stream_offset_seek_remainder_and_variable_frame_spacing() {
        let pts = [0.086, 0.126, 0.246, 0.286];
        for (ordinal, seconds) in pts.into_iter().enumerate() {
            let line = format!("[showinfo@playback @ 0123] n: {ordinal:4} pts: 1376 pts_time:{seconds} duration_time:0.04 fmt:yuv420p");
            assert_eq!(parse(&line).unwrap().unwrap(), Stamp { ordinal, seconds });
        }
        assert_eq!(parse("[showinfo@playback @ 0123] n: 0 pts: 96 pts_time:0.006 fmt:rgba").unwrap().unwrap().seconds, 0.006);
        assert!(parse("[showinfo@playback @ 0123] color_range:tv").is_none());
        assert!(parse("[Parsed_showinfo_0 @ 123] n: 0 pts_time:999").is_none());
        for value in ["N/A", "NaN", "inf"] {
            assert!(parse(&format!("[showinfo@playback @ 123] n: 0 pts_time:{value}")).unwrap().is_err());
        }
    }
    #[test]
    fn mismatched_or_cancelled_timestamps_cannot_present_stale_frames() {
        let control = frame_control();
        let (tx, rx) = mpsc::channel();
        tx.send(Ok(Stamp { ordinal: 1, seconds: 1.0 })).unwrap();
        assert!(next(&rx, &control, 0).is_err());
        control.stop.store(true, Ordering::Relaxed);
        assert!(next(&rx, &control, 1).is_err());
    }
    #[test]
    fn frame_identity_follows_pts_including_initial_track_offset() {
        let times = [0.086, 0.126, 0.246, 0.286];
        assert_eq!(frame_index(Some(&times), 0.246, 99), 2);
        assert_eq!(frame_index(Some(&times), 0.125999, 99), 1);
        assert_eq!(frame_index(None, 100.0, 12), 12);
    }
}
