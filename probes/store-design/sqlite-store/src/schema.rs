// Recommended structure (variant B: one encoded snapshot BLOB per observation).
pub const COMMON: &str = r#"
CREATE TABLE backup_reservation (
    singleton     INTEGER PRIMARY KEY CHECK (singleton = 1),
    last_reserved INTEGER NOT NULL CHECK (last_reserved BETWEEN 1 AND 9223372036854775807)
) STRICT;
CREATE TRIGGER backup_reservation_insert_once BEFORE INSERT ON backup_reservation
WHEN EXISTS (SELECT 1 FROM backup_reservation)
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation already exists'); END;
CREATE TRIGGER backup_reservation_increases BEFORE UPDATE ON backup_reservation
WHEN NEW.singleton IS NOT OLD.singleton OR NEW.last_reserved <= OLD.last_reserved
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation must increase'); END;
CREATE TRIGGER backup_reservation_no_delete BEFORE DELETE ON backup_reservation
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation is never deleted'); END;

CREATE TABLE detection_profile (
    profile_id       INTEGER PRIMARY KEY CHECK (profile_id >= 1),
    rules_version    INTEGER NOT NULL CHECK (rules_version BETWEEN 1 AND 4294967295),
    admitted_sources TEXT    NOT NULL CHECK (admitted_sources IN ('primary', 'search', 'both')),
    content_key      BLOB    NOT NULL UNIQUE
) STRICT;
CREATE TRIGGER detection_profile_append BEFORE INSERT ON detection_profile
WHEN NEW.profile_id <= (SELECT coalesce(max(profile_id), 0) FROM detection_profile)
  OR EXISTS (SELECT 1 FROM detection_profile WHERE content_key = NEW.content_key)
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER detection_profile_no_update BEFORE UPDATE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER detection_profile_no_delete BEFORE DELETE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;

CREATE TABLE profile_pattern (
    profile_id       INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    pattern_position INTEGER NOT NULL CHECK (pattern_position BETWEEN 0 AND 4294967295),
    pattern_text     TEXT    NOT NULL CHECK (length(pattern_text) >= 1),
    PRIMARY KEY (profile_id, pattern_position)
) STRICT, WITHOUT ROWID;
CREATE TRIGGER profile_pattern_dense BEFORE INSERT ON profile_pattern
WHEN NEW.pattern_position IS NOT (SELECT count(*) FROM profile_pattern WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation WHERE profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern positions are dense and append-only'); END;
CREATE TRIGGER profile_pattern_no_update BEFORE UPDATE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;
CREATE TRIGGER profile_pattern_no_delete BEFORE DELETE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;

CREATE TABLE profile_exclusion (
    profile_id         INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    exclusion_position INTEGER NOT NULL CHECK (exclusion_position BETWEEN 0 AND 4294967295),
    target             TEXT    NOT NULL CHECK (target IN ('name', 'kind')),
    exclusion_text     TEXT    NOT NULL,
    PRIMARY KEY (profile_id, exclusion_position)
) STRICT, WITHOUT ROWID;
CREATE TRIGGER profile_exclusion_dense BEFORE INSERT ON profile_exclusion
WHEN NEW.exclusion_position IS NOT (SELECT count(*) FROM profile_exclusion WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation WHERE profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion positions are dense and append-only'); END;
CREATE TRIGGER profile_exclusion_no_update BEFORE UPDATE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;
CREATE TRIGGER profile_exclusion_no_delete BEFORE DELETE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;

CREATE TABLE manual_correction (
    correction_date TEXT NOT NULL PRIMARY KEY
        CHECK (correction_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]' AND date(correction_date) IS correction_date),
    status          TEXT NOT NULL CHECK (status IN ('in-person', 'remote')),
    reason          TEXT CHECK (length(reason) >= 1)
) STRICT, WITHOUT ROWID;

CREATE TABLE holiday (
    holiday_date TEXT NOT NULL PRIMARY KEY
        CHECK (holiday_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]' AND date(holiday_date) IS holiday_date)
) STRICT, WITHOUT ROWID;
"#;

pub const OBS_HEAD: &str = r#"
CREATE TABLE observation (
    observation_number         INTEGER PRIMARY KEY CHECK (observation_number BETWEEN 1 AND 9223372036854775807),
    captured_second            INTEGER NOT NULL CHECK (captured_second BETWEEN -377705023201 AND 253402207200),
    captured_nanosecond        INTEGER NOT NULL CHECK (captured_nanosecond BETWEEN 0 AND 999999999),
    offset_seconds             INTEGER NOT NULL CHECK (offset_seconds BETWEEN -93599 AND 93599),
    local_date                 TEXT    NOT NULL
        CHECK (local_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]' AND date(local_date) IS local_date),
    profile_id                 INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    failure_step               TEXT    CHECK (length(failure_step) BETWEEN 1 AND 64 AND failure_step NOT GLOB '*[^a-z0-9_.-]*'),
    failure_os_error_code      INTEGER CHECK (failure_os_error_code BETWEEN 1 AND 4294967295),
    matched_adapter_position   INTEGER CHECK (matched_adapter_position BETWEEN 0 AND 4294967295),
    matched_candidate_position INTEGER CHECK (matched_candidate_position BETWEEN 0 AND 4294967295),
    matched_pattern_position   INTEGER CHECK (matched_pattern_position BETWEEN 0 AND 4294967295),
"#;

pub const OBS_B_TAIL: &str = r#"
    snapshot                   BLOB    CHECK (length(snapshot) >= 2 AND substr(snapshot, 1, 1) = x'01'),
    CHECK ((snapshot IS NULL) <> (failure_step IS NULL)),
    CHECK (failure_os_error_code IS NULL OR failure_step IS NOT NULL),
    CHECK ((matched_adapter_position IS NULL) = (matched_candidate_position IS NULL)
       AND (matched_adapter_position IS NULL) = (matched_pattern_position IS NULL)),
    CHECK (matched_adapter_position IS NULL OR failure_step IS NULL),
    FOREIGN KEY (profile_id, matched_pattern_position) REFERENCES profile_pattern (profile_id, pattern_position)
) STRICT;
"#;

pub const OBS_C_TAIL: &str = r#"
    snapshot_id                INTEGER REFERENCES snapshot (snapshot_id),
    CHECK ((snapshot_id IS NULL) <> (failure_step IS NULL)),
    CHECK (failure_os_error_code IS NULL OR failure_step IS NOT NULL),
    CHECK ((matched_adapter_position IS NULL) = (matched_candidate_position IS NULL)
       AND (matched_adapter_position IS NULL) = (matched_pattern_position IS NULL)),
    CHECK (matched_adapter_position IS NULL OR failure_step IS NULL),
    FOREIGN KEY (profile_id, matched_pattern_position) REFERENCES profile_pattern (profile_id, pattern_position)
) STRICT;
CREATE TABLE snapshot (
    snapshot_id INTEGER PRIMARY KEY CHECK (snapshot_id >= 1),
    content     BLOB NOT NULL CHECK (length(content) >= 2 AND substr(content, 1, 1) = x'01')
) STRICT;
CREATE TRIGGER snapshot_append BEFORE INSERT ON snapshot
WHEN NEW.snapshot_id <= (SELECT coalesce(max(snapshot_id), 0) FROM snapshot)
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER snapshot_no_update BEFORE UPDATE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER snapshot_no_delete BEFORE DELETE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
"#;

pub const OBS_N_TAIL: &str = r#"
    CHECK (failure_os_error_code IS NULL OR failure_step IS NOT NULL),
    CHECK ((matched_adapter_position IS NULL) = (matched_candidate_position IS NULL)
       AND (matched_adapter_position IS NULL) = (matched_pattern_position IS NULL)),
    CHECK (matched_adapter_position IS NULL OR failure_step IS NULL),
    FOREIGN KEY (profile_id, matched_pattern_position) REFERENCES profile_pattern (profile_id, pattern_position),
    FOREIGN KEY (observation_number, matched_adapter_position, matched_candidate_position)
        REFERENCES suffix_candidate (observation_number, adapter_position, candidate_position)
        DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE adapter (
    observation_number INTEGER NOT NULL REFERENCES observation (observation_number),
    adapter_position   INTEGER NOT NULL CHECK (adapter_position BETWEEN 0 AND 4294967295),
    adapter_name       BLOB    NOT NULL CHECK (length(adapter_name) % 2 = 0),
    adapter_kind       BLOB    NOT NULL CHECK (length(adapter_kind) % 2 = 0),
    PRIMARY KEY (observation_number, adapter_position)
) STRICT, WITHOUT ROWID;
CREATE TRIGGER adapter_append BEFORE INSERT ON adapter
WHEN NEW.adapter_position IS NOT (SELECT count(*) FROM adapter WHERE observation_number = NEW.observation_number)
  OR (SELECT failure_step FROM observation WHERE observation_number = NEW.observation_number) IS NOT NULL
BEGIN SELECT RAISE(ABORT, 'rollcall: adapter positions are dense; failed observations have no adapters'); END;
CREATE TRIGGER adapter_no_update BEFORE UPDATE ON adapter BEGIN SELECT RAISE(ABORT, 'rollcall: append-only'); END;
CREATE TRIGGER adapter_no_delete BEFORE DELETE ON adapter BEGIN SELECT RAISE(ABORT, 'rollcall: append-only'); END;
CREATE TABLE suffix_candidate (
    observation_number INTEGER NOT NULL,
    adapter_position   INTEGER NOT NULL,
    candidate_position INTEGER NOT NULL CHECK (candidate_position BETWEEN 0 AND 4294967295),
    source             TEXT    NOT NULL CHECK (source IN ('primary', 'search')),
    candidate_value    BLOB    NOT NULL CHECK (length(candidate_value) % 2 = 0),
    PRIMARY KEY (observation_number, adapter_position, candidate_position),
    FOREIGN KEY (observation_number, adapter_position) REFERENCES adapter (observation_number, adapter_position)
) STRICT, WITHOUT ROWID;
CREATE TRIGGER suffix_candidate_append BEFORE INSERT ON suffix_candidate
WHEN NEW.candidate_position IS NOT (SELECT count(*) FROM suffix_candidate
     WHERE observation_number = NEW.observation_number AND adapter_position = NEW.adapter_position)
BEGIN SELECT RAISE(ABORT, 'rollcall: candidate positions are dense'); END;
CREATE TRIGGER suffix_candidate_no_update BEFORE UPDATE ON suffix_candidate BEGIN SELECT RAISE(ABORT, 'rollcall: append-only'); END;
CREATE TRIGGER suffix_candidate_no_delete BEFORE DELETE ON suffix_candidate BEGIN SELECT RAISE(ABORT, 'rollcall: append-only'); END;
CREATE TABLE adapter_address (
    observation_number INTEGER NOT NULL,
    adapter_position   INTEGER NOT NULL,
    address_position   INTEGER NOT NULL CHECK (address_position BETWEEN 0 AND 4294967295),
    ipv4               INTEGER NOT NULL CHECK (ipv4 BETWEEN 0 AND 4294967295),
    PRIMARY KEY (observation_number, adapter_position, address_position),
    FOREIGN KEY (observation_number, adapter_position) REFERENCES adapter (observation_number, adapter_position)
) STRICT, WITHOUT ROWID;
CREATE TRIGGER adapter_address_append BEFORE INSERT ON adapter_address
WHEN NEW.address_position IS NOT (SELECT count(*) FROM adapter_address
     WHERE observation_number = NEW.observation_number AND adapter_position = NEW.adapter_position)
BEGIN SELECT RAISE(ABORT, 'rollcall: address positions are dense'); END;
CREATE TRIGGER adapter_address_no_update BEFORE UPDATE ON adapter_address BEGIN SELECT RAISE(ABORT, 'rollcall: append-only'); END;
CREATE TRIGGER adapter_address_no_delete BEFORE DELETE ON adapter_address BEGIN SELECT RAISE(ABORT, 'rollcall: append-only'); END;
"#;

pub const OBS_TRIGGERS: &str = r#"
CREATE TRIGGER observation_append BEFORE INSERT ON observation
WHEN NEW.observation_number <= (SELECT coalesce(max(observation_number), 0) FROM observation)
  OR NOT EXISTS (SELECT 1 FROM profile_pattern WHERE profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: observation numbers increase; profile has a pattern'); END;
CREATE TRIGGER observation_no_update BEFORE UPDATE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;
CREATE TRIGGER observation_no_delete BEFORE DELETE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;
CREATE INDEX observation_by_local_date ON observation
    (local_date, observation_number, captured_second, captured_nanosecond, offset_seconds, matched_adapter_position);
"#;

pub fn ddl(variant: char) -> String {
    let tail = match variant {
        'B' => OBS_B_TAIL,
        'C' => OBS_C_TAIL,
        'N' => OBS_N_TAIL,
        _ => panic!("variant"),
    };
    format!("{COMMON}{OBS_HEAD}{tail}{OBS_TRIGGERS}")
}
