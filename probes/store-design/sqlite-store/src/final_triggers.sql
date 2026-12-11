CREATE TRIGGER observation_insert BEFORE INSERT ON observation
WHEN NEW.observation_number <= (SELECT coalesce(max(observation_number), 0) FROM observation)
  OR NOT EXISTS (SELECT 1 FROM profile_pattern WHERE profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: observation_number must exceed every stored number; profile must have a pattern'); END;
CREATE TRIGGER observation_no_update BEFORE UPDATE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;
CREATE TRIGGER observation_no_delete BEFORE DELETE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;
CREATE TRIGGER snapshot_insert BEFORE INSERT ON snapshot
WHEN NEW.snapshot_id <= (SELECT coalesce(max(snapshot_id), 0) FROM snapshot)
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER snapshot_no_update BEFORE UPDATE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER snapshot_no_delete BEFORE DELETE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER detection_profile_insert BEFORE INSERT ON detection_profile
WHEN NEW.profile_id <= (SELECT coalesce(max(profile_id), 0) FROM detection_profile)
  OR NEW.first_observation_number IS NOT (SELECT coalesce(max(observation_number), 0) + 1 FROM observation)
  OR EXISTS (SELECT 1 FROM detection_profile WHERE content_key = NEW.content_key)
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER detection_profile_no_update BEFORE UPDATE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER detection_profile_no_delete BEFORE DELETE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER profile_pattern_insert BEFORE INSERT ON profile_pattern
WHEN NEW.pattern_position IS NOT (SELECT count(*) FROM profile_pattern WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation
             WHERE observation_number >= (SELECT first_observation_number FROM detection_profile WHERE profile_id = NEW.profile_id)
               AND profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern positions are dense; a used profile is immutable'); END;
CREATE TRIGGER profile_pattern_no_update BEFORE UPDATE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;
CREATE TRIGGER profile_pattern_no_delete BEFORE DELETE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;
CREATE TRIGGER profile_exclusion_insert BEFORE INSERT ON profile_exclusion
WHEN NEW.exclusion_position IS NOT (SELECT count(*) FROM profile_exclusion WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation
             WHERE observation_number >= (SELECT first_observation_number FROM detection_profile WHERE profile_id = NEW.profile_id)
               AND profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion positions are dense; a used profile is immutable'); END;
CREATE TRIGGER profile_exclusion_no_update BEFORE UPDATE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;
CREATE TRIGGER profile_exclusion_no_delete BEFORE DELETE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;
CREATE TRIGGER backup_reservation_insert BEFORE INSERT ON backup_reservation
WHEN EXISTS (SELECT 1 FROM backup_reservation)
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation row already exists'); END;
CREATE TRIGGER backup_reservation_increase BEFORE UPDATE ON backup_reservation
WHEN NEW.singleton IS NOT OLD.singleton OR NEW.last_reserved <= OLD.last_reserved
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation only increases'); END;
CREATE TRIGGER backup_reservation_no_delete BEFORE DELETE ON backup_reservation
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation is never deleted'); END;
