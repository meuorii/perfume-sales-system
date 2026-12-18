CREATE TABLE hsi.sales (
 id uuid PRIMARY KEY,
 reference text NOT NULL UNIQUE,
 receipt_reference text UNIQUE,
 status text NOT NULL CHECK (status IN ('pending','completed','cancelled','voided')),
 subtotal numeric(18,2) NOT NULL CHECK (subtotal >= 0),
 discount numeric(18,2) NOT NULL CHECK (discount BETWEEN 0 AND subtotal),
 total numeric(18,2) NOT NULL CHECK (total = subtotal - discount),
 payment_method text NOT NULL CHECK (payment_method IN ('cash','gcash','bank')),
 amount_received numeric(18,2) CHECK (amount_received >= 0),
 change_amount numeric(18,2) CHECK (change_amount >= 0),
 payment_reference text CHECK (length(payment_reference) <= 120),
 created_at timestamptz NOT NULL DEFAULT now(),
 completed_at timestamptz,
 cancelled_at timestamptz,
 voided_at timestamptz,
 void_reason text CHECK (length(void_reason) <= 500),
 version bigint NOT NULL DEFAULT 0,
 CHECK (status NOT IN ('completed','voided') OR (completed_at IS NOT NULL AND receipt_reference IS NOT NULL)),
 CHECK (status <> 'voided' OR (voided_at IS NOT NULL AND length(btrim(void_reason)) > 0))
);
CREATE INDEX sales_date_idx ON hsi.sales(created_at DESC, id DESC);
CREATE INDEX sales_status_idx ON hsi.sales(status, created_at DESC, id DESC);
CREATE TABLE hsi.sale_items (
 sale_id uuid NOT NULL REFERENCES hsi.sales(id),
 product_id uuid NOT NULL REFERENCES hsi.products(id),
 product_name text NOT NULL,
 volume_ml integer NOT NULL CHECK (volume_ml > 0),
 quantity integer NOT NULL CHECK (quantity BETWEEN 1 AND 1000000),
 unit_price numeric(18,2) NOT NULL CHECK (unit_price > 0),
 unit_cost numeric(22,8) NOT NULL CHECK (unit_cost >= 0),
 subtotal numeric(18,2) NOT NULL CHECK (subtotal = unit_price * quantity),
 PRIMARY KEY(sale_id, product_id)
);
CREATE INDEX sale_items_product_idx ON hsi.sale_items(product_id);
CREATE TABLE hsi.sale_events (
 id uuid PRIMARY KEY,
 sale_id uuid NOT NULL REFERENCES hsi.sales(id),
 status text NOT NULL CHECK (status IN ('pending','completed','cancelled','voided')),
 reason text,
 created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX sale_events_sale_idx ON hsi.sale_events(sale_id, created_at, id);
ALTER TABLE hsi.stock_movements ADD CONSTRAINT movements_sale_fk FOREIGN KEY(sale_id) REFERENCES hsi.sales(id);
REVOKE ALL ON hsi.sales, hsi.sale_items, hsi.sale_events FROM PUBLIC;
DO $$
DECLARE r text;
BEGIN
 FOREACH r IN ARRAY ARRAY['anon','authenticated'] LOOP
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = r) THEN
   EXECUTE format('REVOKE ALL ON hsi.sales, hsi.sale_items, hsi.sale_events FROM %I',r);
  END IF;
 END LOOP;
END $$;
