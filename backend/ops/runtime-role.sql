-- Run as the dedicated HSI schema owner after creating the hsi_app login.
-- Create the login and set its password separately using psql's \password.
-- This script grants only permissions needed by the running API.
GRANT USAGE ON SCHEMA hsi TO hsi_app;
GRANT SELECT ON hsi.users TO hsi_app;
GRANT UPDATE (password_hash, credential_version, password_changed_at, updated_at) ON hsi.users TO hsi_app;
GRANT SELECT, INSERT ON hsi.sessions TO hsi_app;
GRANT UPDATE (revoked_at) ON hsi.sessions TO hsi_app;
GRANT SELECT, INSERT ON hsi.products, hsi.sales TO hsi_app;
GRANT UPDATE (name, volume_ml, selling_price, average_cost, stock, reserved, low_threshold, image_key, archived_at, version, updated_at) ON hsi.products TO hsi_app;
GRANT UPDATE (status, receipt_reference, subtotal, discount, total, payment_method, amount_received, change_amount, payment_reference, completed_at, cancelled_at, voided_at, void_reason, version) ON hsi.sales TO hsi_app;
GRANT SELECT, INSERT ON hsi.stock_movements, hsi.operation_keys, hsi.sale_events TO hsi_app;
GRANT SELECT, INSERT, DELETE ON hsi.sale_items TO hsi_app;
GRANT UPDATE (unit_cost) ON hsi.sale_items TO hsi_app;
GRANT SELECT, INSERT, DELETE ON hsi.storage_cleanup TO hsi_app;

