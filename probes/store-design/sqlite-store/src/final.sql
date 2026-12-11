CREATE TABLE detection_profile (
    profile_id                INTEGER PRIMARY KEY CHECK (profile_id >= 1),
    rules_version             INTEGER NOT NULL CHECK (rules_version BETWEEN 1 AND 4294967295),
    admitted_sources          TEXT    NOT NULL CHECK (admitted_sources IN ('primary', 'search', 'both')),
    first_observation_number  INTEGER NOT NULL CHECK (first_observation_number BETWEEN 1 AND 9223372036854775807),
    content_key               BLOB    NOT NULL UNIQUE
) STRICT;
CREATE TABLE profile_pattern (
    profile_id       INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    pattern_position INTEGER NOT NULL CHECK (pattern_position BETWEEN 0 AND 4294967295),
    pattern_text     TEXT    NOT NULL CHECK (length(pattern_text) >= 1),
    PRIMARY KEY (profile_id, pattern_position)
) STRICT, WITHOUT ROWID;
CREATE TABLE profile_exclusion (
    profile_id         INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    exclusion_position INTEGER NOT NULL CHECK (exclusion_position BETWEEN 0 AND 4294967295),
    target             TEXT    NOT NULL CHECK (target IN ('name', 'kind')),
    exclusion_text     TEXT    NOT NULL,
    PRIMARY KEY (profile_id, exclusion_position)
) STRICT, WITHOUT ROWID;
CREATE TABLE snapshot (
    snapshot_id INTEGER PRIMARY KEY CHECK (snapshot_id >= 1),
    content     BLOB    NOT NULL CHECK (length(content) >= 2 AND substr(content, 1, 1) = x'01')
) STRICT;
CREATE TABLE observation (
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
) STRICT;
CREATE INDEX observation_by_local_date ON observation
    (local_date, observation_number, captured_second, captured_nanosecond, offset_seconds, matched_adapter_position);
CREATE TABLE manual_correction (
    correction_date TEXT NOT NULL PRIMARY KEY CHECK (correction_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                     AND date(correction_date) IS correction_date),
    status          TEXT NOT NULL CHECK (status IN ('in-person', 'remote')),
    reason          TEXT CHECK (length(reason) >= 1)
) STRICT, WITHOUT ROWID;
CREATE TABLE holiday (
    holiday_date TEXT NOT NULL PRIMARY KEY CHECK (holiday_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                  AND date(holiday_date) IS holiday_date)
) STRICT, WITHOUT ROWID;
CREATE TABLE backup_reservation (
    singleton     INTEGER PRIMARY KEY CHECK (singleton = 1),
    last_reserved INTEGER NOT NULL CHECK (last_reserved BETWEEN 1 AND 9223372036854775807)
) STRICT;
