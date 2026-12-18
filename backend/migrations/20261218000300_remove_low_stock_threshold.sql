-- The column-local check and column privileges are removed with the column.
-- RESTRICT stops if other database objects depend on it.
ALTER TABLE hsi.products DROP COLUMN IF EXISTS low_threshold RESTRICT;
