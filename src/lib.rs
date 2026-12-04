use bstr::ByteSlice;
use duration_str::DError;
use lazy_static::lazy_static;
use needletail::parser::SequenceRecord;
use regex::bytes::Regex;
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime, PrimitiveDateTime, UtcOffset};

lazy_static! {
    pub static ref DATETIME_RE: Regex = Regex::new(r"(start_time=|st:Z:)(?P<time>\S+)\s*").unwrap();
}

pub trait FastxRecordExt {
    fn start_time(&self) -> Option<PrimitiveDateTime>;
}

impl FastxRecordExt for SequenceRecord<'_> {
    fn start_time(&self) -> Option<PrimitiveDateTime> {
        let caps = DATETIME_RE.captures(self.id())?;
        let m = caps.name("time")?;
        let datetime = m.as_bytes().to_str_lossy();
        parse_rfc3339_as_utc(&datetime)
    }
}

/// Parse an RFC 3339 timestamp and normalise it to UTC.
///
/// ONT headers may carry the UTC offset (`Z`/`+00:00`) on some reads and a local offset
/// (e.g. `+05:30`) on others within the same file. Parsing to a naive `PrimitiveDateTime`
/// would discard the offset and place reads from different offsets on inconsistent clocks,
/// shifting them by the offset difference. Converting every timestamp to UTC first keeps
/// all reads on one clock, so ordering, `--from`/`--to` windows and the hourly summary are
/// correct regardless of the offset each read was stamped with.
pub fn parse_rfc3339_as_utc(datetime: &str) -> Option<PrimitiveDateTime> {
    let odt = OffsetDateTime::parse(datetime, &Rfc3339).ok()?;
    let utc = odt.to_offset(UtcOffset::UTC);
    Some(PrimitiveDateTime::new(utc.date(), utc.time()))
}

pub trait DurationExt {
    fn from_str(s: &str) -> Result<Self, DError>
    where
        Self: Sized;
}

impl DurationExt for Duration {
    fn from_str(s: &str) -> Result<Self, DError> {
        if let Some(pos_s) = s.strip_prefix('-') {
            let dur = duration_str::parse_time(pos_s)?;
            Ok(-1 * dur)
        } else {
            duration_str::parse_time(s)
        }
    }
}

pub fn valid_indices(
    timestamps: &[PrimitiveDateTime],
    earliest: &PrimitiveDateTime,
    latest: &PrimitiveDateTime,
) -> (Vec<bool>, usize) {
    let mut to_keep: Vec<bool> = vec![false; timestamps.len()];
    let mut nb_reads_to_keep = 0;
    timestamps.iter().enumerate().for_each(|(i, t)| {
        if earliest <= t && t <= latest {
            to_keep[i] = true;
            nb_reads_to_keep += 1;
        }
    });

    (to_keep, nb_reads_to_keep)
}

/// One row of the per-hour sequencing summary printed by `--show`.
#[derive(Debug, PartialEq, Eq)]
pub struct HourRow {
    /// Upper bound of the hour bin, in whole hours since the first read. This is exactly
    /// the value to pass to `--to` to obtain the subset up to and including this hour.
    pub hour: i64,
    /// Number of reads whose start time falls within this hour.
    pub reads: u64,
    /// Number of sequenced bases within this hour.
    pub bases: u64,
    /// Running total of bases up to and including this hour.
    pub cumulative_bases: u64,
}

/// Summarise reads and bases for each hour since the first read's start time.
///
/// `pairs` holds `(start_time, num_bases)` for every read, in any order; the pairs are
/// binned by the whole hour elapsed since `first`. Hours with no reads are still emitted
/// (as zero rows) so the cumulative column stays contiguous, and the final partial hour
/// is included as its own row.
pub fn hourly_summary(
    pairs: &[(PrimitiveDateTime, u64)],
    first: &PrimitiveDateTime,
) -> Vec<HourRow> {
    if pairs.is_empty() {
        return vec![];
    }
    let bin_of = |t: &PrimitiveDateTime| -> usize {
        let secs = (*t - *first).whole_seconds().max(0);
        (secs / 3600) as usize
    };
    let max_bin = pairs.iter().map(|(t, _)| bin_of(t)).max().unwrap_or(0);
    let mut reads = vec![0u64; max_bin + 1];
    let mut bases = vec![0u64; max_bin + 1];
    for (t, len) in pairs {
        let b = bin_of(t);
        reads[b] += 1;
        bases[b] += *len;
    }
    let mut rows = Vec::with_capacity(max_bin + 1);
    let mut cumulative = 0u64;
    for bin in 0..=max_bin {
        cumulative += bases[bin];
        rows.push(HourRow {
            hour: bin as i64 + 1,
            reads: reads[bin],
            bases: bases[bin],
            cumulative_bases: cumulative,
        });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use needletail::parse_fastx_file;
    use std::io::Write;
    use tempfile::Builder;
    use time::macros::{date, time};
    use time::Duration;

    #[test]
    fn test_no_start_time() {
        let text = "@read1\nA\n+\n1";
        let mut file = Builder::new().suffix(".fa").tempfile().unwrap();
        file.write_all(text.as_bytes()).unwrap();

        let mut reader = parse_fastx_file(file.path()).unwrap();
        let rec = reader.next().unwrap();
        let record = rec.unwrap();

        let actual = record.start_time();
        let expected = None;

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_start_time_old_valid() {
        let text = "@read1 ch=352 start_time=2022-12-12T18:39:27Z model_version_id=2021\nA\n+\n1";
        let mut file = Builder::new().suffix(".fa").tempfile().unwrap();
        file.write_all(text.as_bytes()).unwrap();

        let mut reader = parse_fastx_file(file.path()).unwrap();
        let rec = reader.next().unwrap();
        let record = rec.unwrap();

        let actual = record.start_time().unwrap();
        let expected = PrimitiveDateTime::new(date!(2022 - 12 - 12), time!(18:39:27));

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_start_time_offset_valid() {
        let text =
            "@read1 ch=352 start_time=2021-07-08T17:47:25+01:00 model_version_id=2021\nA\n+\n1";
        let mut file = Builder::new().suffix(".fa").tempfile().unwrap();
        file.write_all(text.as_bytes()).unwrap();

        let mut reader = parse_fastx_file(file.path()).unwrap();
        let rec = reader.next().unwrap();
        let record = rec.unwrap();

        let actual = record.start_time().unwrap();
        // 17:47:25+01:00 normalised to UTC
        let expected = PrimitiveDateTime::new(date!(2021 - 07 - 08), time!(16:47:25));

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_start_time_offset_with_micro_valid() {
        let text = "@read1 ch=352 start_time=2021-07-08T17:47:25.558027+01:00 model_version_id=2021\nA\n+\n1";
        let mut file = Builder::new().suffix(".fa").tempfile().unwrap();
        file.write_all(text.as_bytes()).unwrap();

        let mut reader = parse_fastx_file(file.path()).unwrap();
        let rec = reader.next().unwrap();
        let record = rec.unwrap();

        let actual = record.start_time().unwrap();
        // 17:47:25.558027+01:00 normalised to UTC
        let expected = PrimitiveDateTime::new(date!(2021 - 07 - 08), time!(16:47:25.558027));

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_start_time_invalid_without_z() {
        let text = "@read1 ch=352 start_time=2022-12-12T18:39:27 model_version_id=2021\nA\n+\n1";
        let mut file = Builder::new().suffix(".fa").tempfile().unwrap();
        file.write_all(text.as_bytes()).unwrap();

        let mut reader = parse_fastx_file(file.path()).unwrap();
        let rec = reader.next().unwrap();
        let record = rec.unwrap();

        let actual = record.start_time();
        assert!(actual.is_none())
    }

    #[test]
    fn test_start_time_invalid() {
        let text = "@read1 ch=352 start_time=2022-12-12T18:39Z model_version_id=2021\nA\n+\n1";
        let mut file = Builder::new().suffix(".fa").tempfile().unwrap();
        file.write_all(text.as_bytes()).unwrap();

        let mut reader = parse_fastx_file(file.path()).unwrap();
        let rec = reader.next().unwrap();
        let record = rec.unwrap();

        let actual = record.start_time();
        let expected = None;

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_bam_tag_start_time_is_valid() {
        let text = "@read1 st:Z:2023-08-07T13:14:42.356+00:00\nA\n+\n1";
        let mut file = Builder::new().suffix(".fa").tempfile().unwrap();
        file.write_all(text.as_bytes()).unwrap();

        let mut reader = parse_fastx_file(file.path()).unwrap();
        let rec = reader.next().unwrap();
        let record = rec.unwrap();

        let actual = record.start_time().unwrap();
        let expected = PrimitiveDateTime::new(date!(2023 - 08 - 07), time!(13:14:42.356));

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_duration_from_str_negative() {
        let s = "-1h";
        let actual = Duration::from_str(s).unwrap();
        let expected = Duration::hours(-1);

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_duration_from_str_negative_invalid() {
        let s = "1d-1h";
        let actual = Duration::from_str(s);
        assert!(actual.is_err())
    }

    #[test]
    fn test_duration_from_str() {
        let s = "11h30min";
        let actual = Duration::from_str(s).unwrap();
        let expected = Duration::seconds(41_400);

        assert_eq!(actual, expected)
    }

    #[test]
    fn test_duration_from_str_invalid() {
        let s = "11h30min12foo";
        let actual = Duration::from_str(s);
        assert!(actual.is_err())
    }

    #[test]
    fn test_mixed_offsets_normalise_to_same_instant() {
        // the same instant stamped in two different offsets must compare equal once
        // normalised to UTC (this is the NB46/NB47 mixed-offset case)
        let utc = parse_rfc3339_as_utc("2026-11-11T11:05:34+00:00").unwrap();
        let ist = parse_rfc3339_as_utc("2026-11-11T16:35:34+05:30").unwrap();
        assert_eq!(utc, ist);
        assert_eq!(
            utc,
            PrimitiveDateTime::new(date!(2026 - 11 - 11), time!(11:05:34))
        );
    }

    #[test]
    fn test_hourly_summary_no_phantom_gap_across_offsets() {
        // two reads 30 min apart, stamped in different offsets but the same real hour;
        // without UTC normalisation these would land ~5.5h apart
        let first = parse_rfc3339_as_utc("2026-11-11T11:05:00+00:00").unwrap();
        let pairs = vec![
            (parse_rfc3339_as_utc("2026-11-11T11:05:00+00:00").unwrap(), 100),
            (parse_rfc3339_as_utc("2026-11-11T16:35:00+05:30").unwrap(), 200), // == 11:05:00 UTC
        ];
        let rows = hourly_summary(&pairs, &first);
        // both reads fall in hour 1; no empty hours are manufactured
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0],
            HourRow { hour: 1, reads: 2, bases: 300, cumulative_bases: 300 }
        );
    }

    #[test]
    fn test_hourly_summary_empty() {
        let first = PrimitiveDateTime::new(date!(2022 - 12 - 12), time!(12:00:00));
        assert!(hourly_summary(&[], &first).is_empty());
    }

    #[test]
    fn test_hourly_summary_bins_and_gaps() {
        let first = PrimitiveDateTime::new(date!(2022 - 12 - 12), time!(12:00:00));
        let pairs = vec![
            // hour 1 (0-1h): two reads
            (PrimitiveDateTime::new(date!(2022 - 12 - 12), time!(12:30:00)), 100),
            (PrimitiveDateTime::new(date!(2022 - 12 - 12), time!(12:45:00)), 50),
            // nothing in hour 2 (1-2h)
            // hour 3 (2-3h): one read
            (PrimitiveDateTime::new(date!(2022 - 12 - 12), time!(14:10:00)), 200),
        ];
        let rows = hourly_summary(&pairs, &first);

        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[0],
            HourRow { hour: 1, reads: 2, bases: 150, cumulative_bases: 150 }
        );
        // empty hour is emitted so the cumulative column is contiguous
        assert_eq!(
            rows[1],
            HourRow { hour: 2, reads: 0, bases: 0, cumulative_bases: 150 }
        );
        assert_eq!(
            rows[2],
            HourRow { hour: 3, reads: 1, bases: 200, cumulative_bases: 350 }
        );
    }
}
