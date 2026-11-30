CREATE TABLE participants (
  id BIGSERIAL PRIMARY KEY,
  name TEXT NOT NULL,
  contact_type TEXT NOT NULL CHECK (contact_type IN ('email','phone')),
  contact_value TEXT NOT NULL,
  book_title TEXT NOT NULL,
  preferred_language TEXT NOT NULL DEFAULT 'mr' CHECK (preferred_language IN ('en','mr')),
  verified_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE(contact_type, contact_value)
);
CREATE TABLE otp_challenges (
  id BIGSERIAL PRIMARY KEY,
  contact_type TEXT NOT NULL CHECK (contact_type IN ('email','phone')),
  contact_value TEXT NOT NULL,
  otp_hash TEXT NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL,
  attempts INTEGER NOT NULL DEFAULT 0,
  consumed_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE reading_entries (
  id BIGSERIAL PRIMARY KEY,
  participant_id BIGINT NOT NULL REFERENCES participants(id),
  reading_date DATE NOT NULL,
  pages INTEGER NOT NULL CHECK (pages >= 0 AND pages <= 5000),
  submitted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  review_flag BOOLEAN NOT NULL DEFAULT false,
  review_note TEXT,
  UNIQUE(participant_id, reading_date)
);
