CREATE TABLE hsi.products (
 id uuid PRIMARY KEY,
 name text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 160),
 volume_ml integer NOT NULL CHECK (volume_ml BETWEEN 1 AND 100000),
 selling_price numeric(18,2) NOT NULL CHECK (selling_price > 0),
 average_cost numeric(22,8) CHECK (average_cost >= 0),
 stock integer NOT NULL DEFAULT 0 CHECK (stock BETWEEN 0 AND 100000000),
 reserved integer NOT NULL DEFAULT 0 CHECK (reserved BETWEEN 0 AND stock),
 low_threshold integer NOT NULL DEFAULT 0 CHECK (low_threshold BETWEEN 0 AND 100000000),
 image_key text,
 archived_at timestamptz,
 version bigint NOT NULL DEFAULT 0,
 created_at timestamptz NOT NULL DEFAULT now(),
 updated_at timestamptz NOT NULL DEFAULT now(),
 CHECK (stock = 0 OR average_cost IS NOT NULL)
);
CREATE INDEX products_name_idx ON hsi.products (lower(name), id);
CREATE INDEX products_active_idx ON hsi.products (created_at, id) WHERE archived_at IS NULL;
CREATE TABLE hsi.stock_movements (
 id uuid PRIMARY KEY,
 product_id uuid NOT NULL REFERENCES hsi.products(id),
 product_name text NOT NULL,
 kind text NOT NULL CHECK (kind IN ('opening','restock','adjustment_in','adjustment_out','sale','sale_void')),
 quantity integer NOT NULL CHECK (quantity <> 0),
 previous_stock integer NOT NULL CHECK (previous_stock >= 0),
 new_stock integer NOT NULL CHECK (new_stock >= 0 AND new_stock = previous_stock + quantity),
 unit_cost numeric(22,8) NOT NULL CHECK (unit_cost >= 0),
 value numeric(30,8) NOT NULL CHECK (value >= 0),
 reason text NOT NULL,
 notes text,
 valuation text NOT NULL,
 sale_id uuid,
 created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX movements_product_idx ON hsi.stock_movements(product_id, created_at DESC, id DESC);
CREATE INDEX movements_date_idx ON hsi.stock_movements(created_at DESC, id DESC);
CREATE TABLE hsi.operation_keys (
 operation text NOT NULL,
 key uuid NOT NULL,
 fingerprint bytea NOT NULL CHECK (octet_length(fingerprint) = 32),
 result_id uuid NOT NULL,
 PRIMARY KEY(operation, key)
);
CREATE TABLE hsi.storage_cleanup (
 object_key text PRIMARY KEY,
 created_at timestamptz NOT NULL DEFAULT now()
);
REVOKE ALL ON hsi.products, hsi.stock_movements, hsi.operation_keys, hsi.storage_cleanup FROM PUBLIC;
DO $$
DECLARE r text;
BEGIN
 FOREACH r IN ARRAY ARRAY['anon','authenticated'] LOOP
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = r) THEN
   EXECUTE format('REVOKE ALL ON hsi.products, hsi.stock_movements, hsi.operation_keys, hsi.storage_cleanup FROM %I',r);
  END IF;
 END LOOP;
END $$;
