CREATE TABLE hsi.expenses (
 id uuid PRIMARY KEY,
 description text NOT NULL CHECK (length(btrim(description)) BETWEEN 1 AND 160),
 category text NOT NULL CHECK (category IN ('packaging','marketing','supplies','transportation','other')),
 amount numeric(18,2) NOT NULL CHECK (amount > 0 AND amount <= 1000000000),
 expense_date date NOT NULL,
 notes text CHECK (length(notes) <= 1000),
 status text NOT NULL DEFAULT 'active' CHECK (status IN ('active','voided')),
 created_at timestamptz NOT NULL DEFAULT now(),
 updated_at timestamptz NOT NULL DEFAULT now(),
 voided_at timestamptz,
 void_reason text CHECK (length(void_reason) <= 500),
 version bigint NOT NULL DEFAULT 0,
 CHECK ((status='active' AND voided_at IS NULL AND void_reason IS NULL) OR
        (status='voided' AND voided_at IS NOT NULL AND void_reason IS NOT NULL AND length(btrim(void_reason)) > 0))
);
CREATE INDEX expenses_date_idx ON hsi.expenses(expense_date DESC,id DESC);
CREATE INDEX expenses_category_date_idx ON hsi.expenses(category,expense_date DESC,id DESC);
CREATE INDEX expenses_status_date_idx ON hsi.expenses(status,expense_date DESC,id DESC);
CREATE TABLE hsi.business_settings (
 singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
 business_name text NOT NULL DEFAULT 'HSI Motivational Perfumes' CHECK (length(btrim(business_name)) BETWEEN 1 AND 120),
 contact_number text CHECK (length(contact_number) <= 40),
 contact_email text CHECK (length(contact_email) <= 254),
 business_address text CHECK (length(business_address) <= 300),
 receipt_name text CHECK (length(btrim(receipt_name)) BETWEEN 1 AND 120),
 receipt_show_contacts boolean NOT NULL DEFAULT false,
 receipt_footer text CHECK (length(receipt_footer) <= 500),
 version bigint NOT NULL DEFAULT 0,
 updated_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO hsi.business_settings(singleton) VALUES(true);
ALTER TABLE hsi.sales ADD COLUMN receipt_snapshot jsonb;
-- Earlier receipts used a fixed wordmark and had no contact or footer fields.
UPDATE hsi.sales SET receipt_snapshot = '{"businessName":"HSI Motivational Perfumes","contactNumber":null,"contactEmail":null,"address":null,"footer":null,"legacy":true}'::jsonb
 WHERE status IN ('completed','voided');
CREATE INDEX sales_recognized_date_idx ON hsi.sales(completed_at,id) WHERE status='completed';
REVOKE ALL ON hsi.expenses,hsi.business_settings FROM PUBLIC;
DO $$
DECLARE r text;
BEGIN
 FOREACH r IN ARRAY ARRAY['anon','authenticated'] LOOP
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname=r) THEN
   EXECUTE format('REVOKE ALL ON hsi.expenses,hsi.business_settings FROM %I',r);
  END IF;
 END LOOP;
END $$;
