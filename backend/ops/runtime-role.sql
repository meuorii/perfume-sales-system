-- Run as the dedicated HSI schema owner after creating the hsi_app login.
-- Create the login and set its password separately using psql's \password.
-- This script grants only permissions needed by the running API.
GRANT USAGE ON SCHEMA hsi TO hsi_app;
GRANT SELECT ON hsi.users TO hsi_app;
GRANT UPDATE (password_hash, credential_version, password_changed_at, updated_at) ON hsi.users TO hsi_app;
GRANT SELECT, INSERT ON hsi.sessions TO hsi_app;
GRANT UPDATE (revoked_at) ON hsi.sessions TO hsi_app;

