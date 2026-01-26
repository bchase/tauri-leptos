-- create table if not exists run_file_events (
--   id integer primary key autoincrement,
--   created_at integer not null default (unixepoch()),
--   updated_at integer not null default (unixepoch())
-- );
-- create trigger if not exists set_run_file_events_updated_at
-- after update on run_file_events
-- for each row
-- begin
--   update run_file_events set updated_at = unixepoch() where id = NEW.id;
-- end;
-- select 0;
-- select 0;
-- select 0;

-- create table if not exists files (
--   id integer primary key autoincrement,
--   created_at integer not null default (unixepoch()),
--   updated_at integer not null default (unixepoch())
-- );
-- create trigger if not exists set_files_updated_at
-- after update on files
-- for each row
-- begin
--   update files set updated_at = unixepoch() where id = NEW.id;
-- end;
-- select 0;
-- select 0;
-- select 0;

-- create table if not exists tags (
--   id integer primary key autoincrement,
--   name text not null unique,
--   created_at integer not null default (unixepoch()),
--   updated_at integer not null default (unixepoch())
-- );
-- create trigger if not exists set_tags_updated_at
-- after update on tags
-- for each row
-- begin
--   update tags set updated_at = unixepoch() where id = NEW.id;
-- end;
-- select 0;
-- select 0;
-- select 0;

-- create table if not exists file_tags (
--   id integer primary key autoincrement,
--   file_id integer references files(id),
--   tag_id integer references tags(id),
--   created_at integer not null default (unixepoch()),
--   updated_at integer not null default (unixepoch())
-- );
-- create trigger if not exists set_file_tags_updated_at
-- after update on file_tags
-- for each row
-- begin
--   update file_tags set updated_at = unixepoch() where id = NEW.id;
-- end;
-- select 0;
-- select 0;
-- select 0;

CREATE TABLE IF NOT EXISTS tag_colors (
  color TEXT NOT NULL PRIMARY KEY
);
INSERT INTO tag_colors
  (color)
VALUES
  ('red'),
  ('orange'),
  ('yellow'),
  ('green'),
  ('blue'),
  ('purple'),
  ('grey')
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS languages (
  code TEXT NOT NULL PRIMARY KEY,
  name TEXT NOT NULL
);
INSERT INTO languages
  (code, name)
VALUES
  ('en', 'English')
ON CONFLICT DO NOTHING;

-- START ACCOUNT
CREATE TABLE IF NOT EXISTS account (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  -- ACCOUNT
  email TEXT,
  first_name TEXT,
  last_name TEXT,
  session TEXT,
  -- SETTINGS
  auto_tag INTEGER NOT NULL DEFAULT false,
  generated_tag_color TEXT NOT NULL DEFAULT 'grey' REFERENCES tag_colors(color),
  forced_tag_color TEXT NOT NULL DEFAULT 'blue' REFERENCES tag_colors(color),
  faces_tag_color TEXT NOT NULL DEFAULT 'green' REFERENCES tag_colors(color),
  language_code TEXT NOT NULL DEFAULT 'en' REFERENCES languages(code),
  boot_launch INTEGER NOT NULL DEFAULT true,
  tray_icon INTEGER NOT NULL DEFAULT true,
  show_dock INTEGER NOT NULL DEFAULT false
);
CREATE TRIGGER IF NOT EXISTS set_account_updated_at
AFTER UPDATE ON account
FOR EACH ROW
BEGIN
  UPDATE account SET updated_at = unixepoch() WHERE id = NEW.id;
END;
-- END ACCOUNT
INSERT OR IGNORE INTO account (id) VALUES (1);
--
--
--


-- START DIRS
CREATE TABLE IF NOT EXISTS dirs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  path TEXT UNIQUE NOT NULL,
  watched INTERGER NOT NULL DEFAULT false
);
CREATE TRIGGER IF NOT EXISTS set_dirs_updated_at
AFTER UPDATE ON dirs
FOR EACH ROW
BEGIN
  UPDATE dirs SET updated_at = unixepoch() WHERE id = NEW.id;
END;
--
--
--
-- END DIRS

-- START FILES
CREATE TABLE IF NOT EXISTS files (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  dir_id INTEGER NOT NULL REFERENCES dirs(id) ON DELETE SET NULL,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  filename TEXT NOT NULL,
  UNIQUE (dir_id, filename)
);
CREATE TRIGGER IF NOT EXISTS set_files_updated_at
AFTER UPDATE ON files
FOR EACH ROW
BEGIN
  UPDATE files SET updated_at = unixepoch() WHERE id = NEW.id;
END;
--
--
--
-- END FILES

-- START TAGS
CREATE TABLE IF NOT EXISTS tags (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  name TEXT UNIQUE NOT NULL
);
CREATE TRIGGER IF NOT EXISTS set_tags_updated_at
AFTER UPDATE ON tags
FOR EACH ROW
BEGIN
  UPDATE tags SET updated_at = unixepoch() WHERE id = NEW.id;
END;
--
--
--
-- END TAGS

-- START FILE TAGS
CREATE TABLE IF NOT EXISTS file_tags (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  type TEXT NOT NULL CHECK (type IN ('generated', 'suggested', 'forced'))
);
CREATE TRIGGER IF NOT EXISTS set_file_tags_updated_at
AFTER UPDATE ON file_tags
FOR EACH ROW
BEGIN
  UPDATE file_tags SET updated_at = unixepoch() WHERE id = NEW.id;
END;
CREATE UNIQUE INDEX file_tags_file_id_tag_id_type_uniq ON file_tags (file_id, tag_id, type);
--
--
--
-- END FILE TAGS

-- START RUN DIR EVENTS
CREATE TABLE IF NOT EXISTS run_dir_events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  dir_id INTEGER NOT NULL REFERENCES dirs(id) ON DELETE CASCADE,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  dirname TEXT NOT NULL, -- at run time
  prompt TEXT NOT NULL,
  tags_forced_csv TEXT NOT NULL DEFAULT '',
  tags_suggested_csv TEXT NOT NULL DEFAULT ''
);
CREATE TRIGGER IF NOT EXISTS set_run_dir_events_updated_at
AFTER UPDATE ON run_dir_events
FOR EACH ROW
BEGIN
  UPDATE run_dir_events SET updated_at = unixepoch() WHERE id = NEW.id;
END;
--
--
--
-- END RUN DIR EVENTS

-- START RUN FILE EVENTS
CREATE TABLE IF NOT EXISTS run_file_events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  run_dir_event_id INTEGER NOT NULL REFERENCES run_dir_events(id) ON DELETE SET NULL,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  started_at INTEGER,
  filename TEXT NOT NULL, -- at run time
  status TEXT NOT NULL DEFAULT 'waiting' CHECK (status IN ('waiting', 'running', 'completed', 'failed')),
  stage_display_str TEXT NOT NULL DEFAULT 'waiting',
  error TEXT,
  description TEXT,
  tags_forced_csv TEXT NOT NULL DEFAULT '',
  tags_generated_csv TEXT NOT NULL DEFAULT ''
);
CREATE TRIGGER IF NOT EXISTS set_run_file_events_updated_at
AFTER UPDATE ON run_file_events
FOR EACH ROW
BEGIN
  UPDATE run_file_events SET updated_at = unixepoch() WHERE id = NEW.id;
END;
--
--
--
-- END RUN FILE EVENTS


-- START TAG TEMPLATES
CREATE TABLE IF NOT EXISTS tag_templates (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
  tags_type TEXT NOT NULL CHECK (tags_type IN ('forced', 'suggested')),
  tags_csv TEXT NOT NULL DEFAULT ''
);
CREATE TRIGGER IF NOT EXISTS set_tag_templates_updated_at
AFTER UPDATE ON tag_templates
FOR EACH ROW
BEGIN
  UPDATE tag_templates SET updated_at = unixepoch() WHERE id = NEW.id;
END;
--
--
--
-- END TAG TEMPLATES
