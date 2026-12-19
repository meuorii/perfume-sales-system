/** The original HSI artwork, kept at its native aspect ratio. */
export function BrandLogo() {
  return <img className="brand-logo" src={import.meta.env.BASE_URL + 'hsi-logo.png'}
    alt="HSI" width={1200} height={1200} decoding="async" />;
}
