#![expect(dead_code, reason = "scaffold")]

pub(crate) const APPLICATION_ID: u32 = 0x524F_4C4C;
pub(crate) const USER_VERSION: i32 = 1;
pub(crate) const FILE_NAME: &str = "rollcall.sqlite3";

// Detection text is compared with '' because SQLite's length() stops at the first U+0000, which
// detection accepts.
pub(crate) const DDL: &[&str] = &[
    r"CREATE TABLE detection_profile (
    profile_id                INTEGER PRIMARY KEY CHECK (profile_id >= 1),
    rules_version             INTEGER NOT NULL CHECK (rules_version BETWEEN 1 AND 4294967295),
    admitted_sources          TEXT    NOT NULL CHECK (admitted_sources IN ('primary', 'search', 'both')),
    first_observation_number  INTEGER NOT NULL CHECK (first_observation_number BETWEEN 1 AND 9223372036854775807),
    content_key               BLOB    NOT NULL UNIQUE
) STRICT;",
    r"CREATE TABLE profile_pattern (
    profile_id       INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    pattern_position INTEGER NOT NULL CHECK (pattern_position BETWEEN 0 AND 4294967295),
    pattern_text     TEXT    NOT NULL CHECK (pattern_text <> ''),
    PRIMARY KEY (profile_id, pattern_position)
) STRICT, WITHOUT ROWID;",
    r"CREATE TABLE profile_exclusion (
    profile_id         INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    exclusion_position INTEGER NOT NULL CHECK (exclusion_position BETWEEN 0 AND 4294967295),
    target             TEXT    NOT NULL CHECK (target IN ('name', 'description')),
    exclusion_text     TEXT    NOT NULL CHECK (exclusion_text <> ''),
    PRIMARY KEY (profile_id, exclusion_position)
) STRICT, WITHOUT ROWID;",
    r"CREATE TABLE snapshot (
    snapshot_id INTEGER PRIMARY KEY CHECK (snapshot_id >= 1),
    content     BLOB    NOT NULL CHECK (length(content) >= 2 AND substr(content, 1, 1) = x'01')
) STRICT;",
    r"CREATE TABLE observation (
    observation_number         INTEGER PRIMARY KEY CHECK (observation_number BETWEEN 1 AND 9223372036854775807),
    captured_second            INTEGER NOT NULL CHECK (captured_second BETWEEN -377705023201 AND 253402207200),
    captured_nanosecond        INTEGER NOT NULL CHECK (captured_nanosecond BETWEEN 0 AND 999999999),
    offset_seconds             INTEGER NOT NULL CHECK (offset_seconds BETWEEN -93599 AND 93599),
    local_date                 TEXT    NOT NULL CHECK (local_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                   AND date(local_date) IS local_date),
    profile_id                 INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    snapshot_id                INTEGER REFERENCES snapshot (snapshot_id),
    failure_step               TEXT    CHECK (length(failure_step) BETWEEN 1 AND 64
                                              AND failure_step NOT GLOB '*[^a-z0-9_.-]*'),
    failure_os_error_code      INTEGER CHECK (failure_os_error_code BETWEEN 1 AND 4294967295),
    matched_adapter_position   INTEGER CHECK (matched_adapter_position BETWEEN 0 AND 4294967295),
    matched_candidate_position INTEGER CHECK (matched_candidate_position BETWEEN 0 AND 4294967295),
    matched_pattern_position   INTEGER CHECK (matched_pattern_position BETWEEN 0 AND 4294967295),
    CHECK ((snapshot_id IS NULL) <> (failure_step IS NULL)),
    CHECK (failure_os_error_code IS NULL OR failure_step IS NOT NULL),
    CHECK ((matched_adapter_position IS NULL) = (matched_candidate_position IS NULL)
       AND (matched_adapter_position IS NULL) = (matched_pattern_position IS NULL)),
    CHECK (matched_adapter_position IS NULL OR snapshot_id IS NOT NULL),
    FOREIGN KEY (profile_id, matched_pattern_position) REFERENCES profile_pattern (profile_id, pattern_position)
) STRICT;",
    r"CREATE INDEX observation_by_local_date ON observation
    (local_date, observation_number, captured_second, captured_nanosecond, offset_seconds, matched_adapter_position);",
    r"CREATE TABLE manual_override (
    override_date TEXT NOT NULL PRIMARY KEY CHECK (override_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                     AND date(override_date) IS override_date),
    status          TEXT NOT NULL CHECK (status IN ('office', 'remote')),
    reason          TEXT CHECK (length(reason) >= 1)
) STRICT, WITHOUT ROWID;",
    r"CREATE TABLE holiday (
    holiday_date TEXT NOT NULL PRIMARY KEY CHECK (holiday_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                  AND date(holiday_date) IS holiday_date)
) STRICT, WITHOUT ROWID;",
    r"CREATE TABLE backup_reservation (
    singleton     INTEGER PRIMARY KEY CHECK (singleton = 1),
    last_reserved INTEGER NOT NULL CHECK (last_reserved BETWEEN 1 AND 9223372036854775807)
) STRICT;",
    r"CREATE TRIGGER observation_insert BEFORE INSERT ON observation
WHEN NEW.observation_number <= (SELECT coalesce(max(observation_number), 0) FROM observation)
  OR NOT EXISTS (SELECT 1 FROM profile_pattern WHERE profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: observation_number must exceed every stored number; profile must have a pattern'); END;",
    r"CREATE TRIGGER observation_no_update BEFORE UPDATE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;",
    r"CREATE TRIGGER observation_no_delete BEFORE DELETE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;",
    r"CREATE TRIGGER snapshot_insert BEFORE INSERT ON snapshot
WHEN NEW.snapshot_id <= (SELECT coalesce(max(snapshot_id), 0) FROM snapshot)
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;",
    r"CREATE TRIGGER snapshot_no_update BEFORE UPDATE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;",
    r"CREATE TRIGGER snapshot_no_delete BEFORE DELETE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;",
    r"CREATE TRIGGER detection_profile_insert BEFORE INSERT ON detection_profile
WHEN NEW.profile_id <= (SELECT coalesce(max(profile_id), 0) FROM detection_profile)
  OR NEW.first_observation_number IS NOT (SELECT coalesce(max(observation_number), 0) + 1 FROM observation)
  OR EXISTS (SELECT 1 FROM detection_profile WHERE content_key = NEW.content_key)
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;",
    r"CREATE TRIGGER detection_profile_no_update BEFORE UPDATE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;",
    r"CREATE TRIGGER detection_profile_no_delete BEFORE DELETE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;",
    r"CREATE TRIGGER profile_pattern_insert BEFORE INSERT ON profile_pattern
WHEN NEW.pattern_position IS NOT (SELECT count(*) FROM profile_pattern WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation
             WHERE observation_number >= (SELECT first_observation_number FROM detection_profile WHERE profile_id = NEW.profile_id)
               AND profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern positions are dense; a used profile is immutable'); END;",
    r"CREATE TRIGGER profile_pattern_no_update BEFORE UPDATE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;",
    r"CREATE TRIGGER profile_pattern_no_delete BEFORE DELETE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;",
    r"CREATE TRIGGER profile_exclusion_insert BEFORE INSERT ON profile_exclusion
WHEN NEW.exclusion_position IS NOT (SELECT count(*) FROM profile_exclusion WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation
             WHERE observation_number >= (SELECT first_observation_number FROM detection_profile WHERE profile_id = NEW.profile_id)
               AND profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion positions are dense; a used profile is immutable'); END;",
    r"CREATE TRIGGER profile_exclusion_no_update BEFORE UPDATE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;",
    r"CREATE TRIGGER profile_exclusion_no_delete BEFORE DELETE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;",
    r"CREATE TRIGGER backup_reservation_insert BEFORE INSERT ON backup_reservation
WHEN EXISTS (SELECT 1 FROM backup_reservation)
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation row already exists'); END;",
    r"CREATE TRIGGER backup_reservation_increase BEFORE UPDATE ON backup_reservation
WHEN NEW.singleton IS NOT OLD.singleton OR NEW.last_reserved <= OLD.last_reserved
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation only increases'); END;",
    r"CREATE TRIGGER backup_reservation_no_delete BEFORE DELETE ON backup_reservation
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation is never deleted'); END;",
];

#[cfg(test)]
mod tests {
    use super::*;
    use rollcall_detection::profile::{
        AdapterExclusion, DetectionProfile, DetectionSettings, ExclusionText,
    };
    use rollcall_detection::rules::RulesVersion;
    use rollcall_detection::snapshot::SuffixSource;
    use rusqlite::Connection;

    #[test]
    fn ddl_and_detection_agree_on_pattern_beginning_with_u0000() {
        let text = "\0corp.example";
        let exclusion = ExclusionText::new(text.to_owned()).unwrap();
        let settings = DetectionSettings {
            patterns: vec![text.to_owned()],
            sources: vec![SuffixSource::Primary],
            exclusions: vec![AdapterExclusion::Name(exclusion)],
        };
        assert!(DetectionProfile::parse(RulesVersion::CURRENT, settings).is_ok());

        let store = Connection::open_in_memory().unwrap();
        for statement in DDL {
            store.execute_batch(statement).unwrap();
        }
        store
            .execute(
                "INSERT INTO detection_profile VALUES (1, 1, 'primary', 1, x'00')",
                (),
            )
            .unwrap();
        let insert_pattern = |position: u32, text: &str| {
            store.execute(
                "INSERT INTO profile_pattern VALUES (1, ?1, ?2)",
                (position, text),
            )
        };
        let insert_exclusion = |position: u32, text: &str| {
            store.execute(
                "INSERT INTO profile_exclusion VALUES (1, ?1, 'name', ?2)",
                (position, text),
            )
        };
        assert_eq!(insert_pattern(0, text), Ok(1));
        assert_eq!(insert_exclusion(0, text), Ok(1));
        assert!(insert_pattern(1, "").is_err());
        assert!(insert_exclusion(1, "").is_err());
    }
}
