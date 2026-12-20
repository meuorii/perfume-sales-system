-- Read-only. Run in the target database using the runtime connection to see
-- current_user, or as an administrator to inspect hsi_app's effective grants.
SELECT current_user AS connected_role,
       EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'hsi_app') AS runtime_role_exists;

WITH roles AS (
  SELECT current_user::text AS role_name
  UNION
  SELECT rolname::text FROM pg_roles WHERE rolname = 'hsi_app'
), objects(name) AS (
  VALUES ('products'), ('operation_keys'), ('scent_guides'),
         ('scent_guide_notes'), ('scent_guide_occasions'),
         ('scent_guide_related'), ('scent_occasions')
)
SELECT role_name, name, to_regclass('hsi.' || name) IS NOT NULL AS object_exists,
       has_schema_privilege(role_name, 'hsi', 'USAGE') AS schema_usage,
       has_table_privilege(role_name, to_regclass('hsi.' || name), 'SELECT') AS can_select,
       has_table_privilege(role_name, to_regclass('hsi.' || name), 'INSERT') AS can_insert,
       has_table_privilege(role_name, to_regclass('hsi.' || name), 'DELETE') AS can_delete,
       has_any_column_privilege(role_name, to_regclass('hsi.' || name), 'UPDATE') AS can_update_any_column
FROM roles CROSS JOIN objects
ORDER BY role_name, name;
