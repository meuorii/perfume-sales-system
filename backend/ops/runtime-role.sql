-- Run as the dedicated HSI schema owner after creating the hsi_app login.
-- Create the login and set its password separately using psql's \password.
-- This script grants only permissions needed by the running API.
GRANT USAGE ON SCHEMA hsi TO hsi_app;
GRANT SELECT ON hsi.users TO hsi_app;
GRANT UPDATE (password_hash, credential_version, password_changed_at, updated_at) ON hsi.users TO hsi_app;
GRANT SELECT, INSERT ON hsi.sessions TO hsi_app;
GRANT UPDATE (revoked_at) ON hsi.sessions TO hsi_app;
GRANT SELECT, INSERT ON hsi.products, hsi.sales TO hsi_app;
REVOKE DELETE ON hsi.products FROM hsi_app;
GRANT SELECT ON hsi.deleted_product_purchases TO hsi_app;
GRANT EXECUTE ON FUNCTION hsi.delete_unused_product(uuid) TO hsi_app;
GRANT UPDATE (name, volume_ml, selling_price, average_cost, stock, reserved, image_key, archived_at, version, updated_at) ON hsi.products TO hsi_app;
GRANT UPDATE (status, receipt_reference, subtotal, discount, total, payment_method, amount_received, change_amount, payment_reference, completed_at, cancelled_at, voided_at, void_reason, version) ON hsi.sales TO hsi_app;
GRANT SELECT, INSERT ON hsi.stock_movements, hsi.operation_keys, hsi.sale_events TO hsi_app;
GRANT SELECT, INSERT, DELETE ON hsi.sale_items TO hsi_app;
GRANT UPDATE (unit_cost) ON hsi.sale_items TO hsi_app;
GRANT SELECT, INSERT, DELETE ON hsi.storage_cleanup TO hsi_app;


GRANT SELECT, INSERT ON hsi.expenses TO hsi_app;
GRANT UPDATE (description,category,amount,expense_date,notes,status,voided_at,void_reason,updated_at,version) ON hsi.expenses TO hsi_app;
GRANT SELECT ON hsi.business_settings TO hsi_app;
GRANT UPDATE (business_name,contact_number,contact_email,business_address,receipt_name,receipt_show_contacts,receipt_footer,version,updated_at) ON hsi.business_settings TO hsi_app;
GRANT UPDATE (receipt_snapshot) ON hsi.sales TO hsi_app;
GRANT SELECT, INSERT, DELETE ON hsi.scent_guides, hsi.scent_guide_notes, hsi.scent_guide_occasions, hsi.scent_guide_related TO hsi_app;
GRANT UPDATE (slug,short_description,description,scent_profile,weather_rating,status,is_featured,sort_order,published_at,version,updated_at) ON hsi.scent_guides TO hsi_app;
GRANT SELECT ON hsi.scent_occasions TO hsi_app;
GRANT UPDATE (messenger_url) ON hsi.business_settings TO hsi_app;
