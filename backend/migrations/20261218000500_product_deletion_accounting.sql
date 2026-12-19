-- Preserve purchase expenditure after an unused product's inventory history is removed.
CREATE TABLE hsi.deleted_product_purchases (
 movement_id uuid PRIMARY KEY,
 kind text NOT NULL CHECK (kind IN ('opening','restock')),
 value numeric(30,8) NOT NULL CHECK (value >= 0),
 created_at timestamptz NOT NULL
);
CREATE INDEX deleted_product_purchases_date_idx ON hsi.deleted_product_purchases(created_at);
REVOKE ALL ON hsi.deleted_product_purchases FROM PUBLIC;

-- The runtime role can invoke this operation without permission to delete
-- arbitrary movement history. All changes participate in the caller's transaction.
CREATE FUNCTION hsi.delete_unused_product(p_id uuid) RETURNS void
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, hsi AS $$
DECLARE p hsi.products%ROWTYPE;
BEGIN
 SELECT * INTO p FROM hsi.products WHERE id=p_id FOR UPDATE;
 IF NOT FOUND THEN
  RAISE EXCEPTION 'Product missing' USING ERRCODE='P0002';
 END IF;
 IF p.reserved <> 0
    OR EXISTS (SELECT 1 FROM hsi.sale_items WHERE product_id=p_id)
    OR EXISTS (SELECT 1 FROM hsi.stock_movements WHERE product_id=p_id
                AND (kind NOT IN ('opening','restock','adjustment_in','adjustment_out') OR sale_id IS NOT NULL)) THEN
  RAISE EXCEPTION 'Product has protected references' USING ERRCODE='23503';
 END IF;
 INSERT INTO hsi.deleted_product_purchases(movement_id,kind,value,created_at)
 SELECT id,kind,value,created_at FROM hsi.stock_movements
 WHERE product_id=p_id AND kind IN ('opening','restock') AND valuation='purchase_cost';
 DELETE FROM hsi.stock_movements WHERE product_id=p_id
   AND kind IN ('opening','restock','adjustment_in','adjustment_out') AND sale_id IS NULL;
 DELETE FROM hsi.products WHERE id=p_id;
 IF p.image_key IS NOT NULL THEN
  INSERT INTO hsi.storage_cleanup(object_key) VALUES(p.image_key) ON CONFLICT DO NOTHING;
 END IF;
END $$;
REVOKE ALL ON FUNCTION hsi.delete_unused_product(uuid) FROM PUBLIC;
DO $$
DECLARE r text;
BEGIN
 FOREACH r IN ARRAY ARRAY['anon','authenticated'] LOOP
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname=r) THEN
   EXECUTE format('REVOKE ALL ON hsi.deleted_product_purchases FROM %I',r);
   EXECUTE format('REVOKE ALL ON FUNCTION hsi.delete_unused_product(uuid) FROM %I',r);
  END IF;
 END LOOP;
END $$;
