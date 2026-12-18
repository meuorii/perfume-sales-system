-- Run through the explicit migration command. The schema is created by that command.
REVOKE ALL ON SCHEMA hsi FROM PUBLIC;

CREATE TABLE hsi.users (
    id uuid PRIMARY KEY,
    email text NOT NULL UNIQUE CHECK (email = lower(btrim(email)) AND length(email) BETWEEN 3 AND 254),
    password_hash text NOT NULL CHECK (length(password_hash) > 0),
    display_name text,
    is_active boolean NOT NULL DEFAULT true,
    singleton boolean NOT NULL DEFAULT true UNIQUE CHECK (singleton),
    credential_version bigint NOT NULL DEFAULT 0 CHECK (credential_version >= 0),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    password_changed_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE hsi.sessions (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES hsi.users(id),
    token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL CHECK (expires_at > created_at),
    revoked_at timestamptz
);
CREATE INDEX sessions_user_idx ON hsi.sessions(user_id);
CREATE INDEX sessions_expiry_idx ON hsi.sessions(expires_at);
REVOKE ALL ON ALL TABLES IN SCHEMA hsi FROM PUBLIC;

-- Supabase API roles may exist on hosted PostgreSQL. Keep the private schema
-- inaccessible to them even when project default privileges grant table access.
DO $$
DECLARE api_role text;
BEGIN
    FOREACH api_role IN ARRAY ARRAY['anon', 'authenticated'] LOOP
        IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = api_role) THEN
            EXECUTE format('REVOKE ALL ON SCHEMA hsi FROM %I', api_role);
            EXECUTE format('REVOKE ALL ON ALL TABLES IN SCHEMA hsi FROM %I', api_role);
        END IF;
    END LOOP;
END;
$$;

