import { z } from 'zod';

export const occasions = [
  ['everyday', 'Everyday'], ['date-night', 'Date Night'],
  ['formal-events', 'Formal Events'], ['evening', 'Evening'],
] as const;
export const weatherLabels = ['Cold Weather', 'Cool Weather', 'Versatile', 'Warm Weather', 'Hot Weather'] as const;
export const occasionLabel = (slug: string) => occasions.find(([key]) => key === slug)?.[1] ?? slug;
export const scentSchema = z.object({
  slug: z.string(), name: z.string(), volumeMl: z.number(), sellingPrice: z.string(),
  shortDescription: z.string(), description: z.string(), scentProfile: z.string(),
  weatherRating: z.number().int().min(1).max(5), isFeatured: z.boolean(),
  availability: z.enum(['available', 'out_of_stock']), imageUrl: z.string().nullable(),
  inquiryUrl: z.string().nullable(), mainNotes: z.array(z.string()), bestFor: z.array(z.string()),
});
export type Scent = z.infer<typeof scentSchema>;
/** Split short attribute lists while preserving descriptive prose. */
export function formatScentCharacter(value: string | null | undefined): { descriptors: string[]; text: string } {
  const text = value?.trim() ?? '';
  const parts = text.split(',').map(part => part.trim()).filter(Boolean);
  const isList = text.includes(',') && parts.length > 0 && parts.every(part =>
    /^[\p{L}\p{N}][\p{L}\p{N} '’/-]{0,34}$/u.test(part) && part.split(/\s+/).length <= 3
      && !/^(a|an|the|with|and|it|this|that)\b/i.test(part));
  const seen = new Set<string>();
  const descriptors = isList ? parts.filter(part => {
    const key = part.toLocaleLowerCase();
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  }) : [];
  return { descriptors, text };
}
export const catalogSchema = z.object({ items: z.array(scentSchema), total: z.number() });
export const detailSchema = z.object({ scent: scentSchema, relatedScents: z.array(scentSchema) });
export const guideSchema = z.object({
  id: z.string(), productId: z.string(), productName: z.string(), volumeMl: z.number(),
  hasImage: z.boolean(), productActive: z.boolean(), slug: z.string(),
  shortDescription: z.string(), description: z.string(), scentProfile: z.string(),
  weatherRating: z.number().nullable(), status: z.enum(['draft', 'published']),
  isFeatured: z.boolean(), sortOrder: z.number(), version: z.number(),
  mainNotes: z.array(z.string()), bestFor: z.array(z.string()), relatedIds: z.array(z.string()), relatedNames: z.array(z.string()),
});
export type Guide = z.infer<typeof guideSchema>;
export const guidePageSchema = z.object({
  items: z.array(guideSchema), total: z.number(),
  counts: z.object({ published: z.number(), draft: z.number(), featured: z.number() }),
});
export function publicPrice(value: string) {
  const [whole, fraction = ''] = value.split('.');
  return '₱' + whole.replace(/\B(?=(\d{3})+(?!\d))/g, ',') + '.' + fraction.padEnd(2, '0');
}
export function safeInquiry(value: string | null): string | null {
  if (!value) return null;
  try {
    const url = new URL(value);
    return url.protocol === 'https:' && ['m.me','facebook.com','www.facebook.com','messenger.com','www.messenger.com'].includes(url.hostname)
      && !url.username && !url.password && !url.port && !url.search && !url.hash && url.pathname !== '/'
      ? url.href : null;
  } catch { return null; }
}
export function catalogParams(values: { search?: string; bestFor?: string; availability?: string; sort?: string; page?: string }) {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(values)) if (value && value !== 'all' && !(key === 'sort' && value === 'name') && !(key === 'page' && value === '1')) params.set(key, value);
  return params;
}
/** Keep other selections when changing a filter, and restart at the first page. */
export function updateCatalogParams(params: URLSearchParams, key: string, value: string) {
  const next = new URLSearchParams(params);
  if (value && value !== 'all' && !(key === 'sort' && value === 'name')) next.set(key, value);
  else next.delete(key);
  if (key !== 'page') next.delete('page');
  return next;
}
export function validateGuide(v: Pick<Guide, 'slug'|'mainNotes'|'bestFor'|'weatherRating'|'shortDescription'|'description'|'scentProfile'>, publishing: boolean) {
  const errors: Record<string, string> = {};
  if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(v.slug) || v.slug.length > 100) errors.slug = 'Use lowercase letters, numbers and single hyphens.';
  const notes = v.mainNotes.map(n => n.trim().replace(/\s+/g, ' ').toLowerCase());
  if (notes.some(n => !n || n.length > 80) || new Set(notes).size !== notes.length || notes.length > 12) errors.mainNotes = 'Use up to 12 unique notes.';
  if (publishing) {
    for (const field of ['shortDescription','description','scentProfile'] as const) if (!v[field].trim()) errors[field] = 'Required for publication.';
    if (!notes.length) errors.mainNotes = 'Add at least one note.';
    if (!v.bestFor.length) errors.bestFor = 'Select an occasion.';
    if (!v.weatherRating || v.weatherRating < 1 || v.weatherRating > 5) errors.weatherRating = 'Choose a weather rating.';
  }
  return errors;
}
