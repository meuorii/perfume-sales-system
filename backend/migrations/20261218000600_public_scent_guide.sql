CREATE TABLE hsi.scent_guides (
 id uuid PRIMARY KEY,
 product_id uuid NOT NULL UNIQUE REFERENCES hsi.products(id) ON DELETE RESTRICT,
 slug text NOT NULL UNIQUE CHECK (length(slug) BETWEEN 1 AND 100 AND slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
 short_description text CHECK (length(short_description) <= 240),
 description text CHECK (length(description) <= 5000),
 scent_profile text CHECK (length(scent_profile) <= 160),
 weather_rating smallint CHECK (weather_rating BETWEEN 1 AND 5),
 status text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','published')),
 is_featured boolean NOT NULL DEFAULT false,
 sort_order integer NOT NULL DEFAULT 0 CHECK (sort_order BETWEEN 0 AND 100000),
 published_at timestamptz,
 version bigint NOT NULL DEFAULT 0,
 created_at timestamptz NOT NULL DEFAULT now(),
 updated_at timestamptz NOT NULL DEFAULT now(),
 CHECK (status <> 'published' OR (short_description IS NOT NULL AND description IS NOT NULL
   AND scent_profile IS NOT NULL AND weather_rating IS NOT NULL AND published_at IS NOT NULL))
);
CREATE INDEX scent_guides_public_idx ON hsi.scent_guides(sort_order,id) WHERE status='published';
CREATE TABLE hsi.scent_guide_notes (
 id uuid PRIMARY KEY,
 guide_id uuid NOT NULL REFERENCES hsi.scent_guides(id) ON DELETE CASCADE,
 note_name text NOT NULL CHECK (length(btrim(note_name)) BETWEEN 1 AND 80),
 sort_order integer NOT NULL CHECK (sort_order >= 0)
);
CREATE UNIQUE INDEX scent_guide_notes_name_idx ON hsi.scent_guide_notes(guide_id,lower(note_name));
CREATE TABLE hsi.scent_occasions (
 id uuid PRIMARY KEY, slug text NOT NULL UNIQUE, name text NOT NULL, sort_order integer NOT NULL
);
INSERT INTO hsi.scent_occasions VALUES
 ('00000000-0000-4000-8000-000000000001','everyday','Everyday',1),
 ('00000000-0000-4000-8000-000000000002','date-night','Date Night',2),
 ('00000000-0000-4000-8000-000000000003','formal-events','Formal Events',3),
 ('00000000-0000-4000-8000-000000000004','evening','Evening',4);
CREATE TABLE hsi.scent_guide_occasions (
 guide_id uuid NOT NULL REFERENCES hsi.scent_guides(id) ON DELETE CASCADE,
 occasion_id uuid NOT NULL REFERENCES hsi.scent_occasions(id) ON DELETE RESTRICT,
 PRIMARY KEY(guide_id,occasion_id)
);
CREATE INDEX scent_guide_occasions_occasion_idx ON hsi.scent_guide_occasions(occasion_id,guide_id);
CREATE TABLE hsi.scent_guide_related (
 guide_id uuid NOT NULL REFERENCES hsi.scent_guides(id) ON DELETE CASCADE,
 related_guide_id uuid NOT NULL REFERENCES hsi.scent_guides(id) ON DELETE CASCADE,
 sort_order integer NOT NULL CHECK (sort_order >= 0),
 PRIMARY KEY(guide_id,related_guide_id), CHECK (guide_id <> related_guide_id)
);
CREATE INDEX scent_guide_related_reverse_idx ON hsi.scent_guide_related(related_guide_id);
ALTER TABLE hsi.business_settings ADD COLUMN messenger_url text CHECK (length(messenger_url) <= 300);
REVOKE ALL ON hsi.scent_guides,hsi.scent_guide_notes,hsi.scent_occasions,hsi.scent_guide_occasions,hsi.scent_guide_related FROM PUBLIC;
DO $$ DECLARE r text; BEGIN
 FOREACH r IN ARRAY ARRAY['anon','authenticated'] LOOP
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname=r) THEN
   EXECUTE format('REVOKE ALL ON hsi.scent_guides,hsi.scent_guide_notes,hsi.scent_occasions,hsi.scent_guide_occasions,hsi.scent_guide_related FROM %I',r);
  END IF;
 END LOOP;
END $$;
