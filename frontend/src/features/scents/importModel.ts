import { z } from 'zod';

export const importGuideSchema = z.object({
  productName:z.string(), slug:z.string(), shortDescription:z.string(), description:z.string(),
  scentProfile:z.string(), mainNotes:z.array(z.string()), bestFor:z.array(z.string()),
  weatherRating:z.number().int(), relatedSlugs:z.array(z.string()), isFeatured:z.boolean(), sortOrder:z.number().int(),
}).strict();
export const importDocumentSchema = z.object({
  schemaVersion:z.number().int(), guides:z.array(importGuideSchema),
}).strict();
export const importProductSchema = z.object({
  id:z.string(), name:z.string(), volumeMl:z.number(), sellingPrice:z.string(), hasImage:z.boolean(), active:z.boolean(),
});
export const importItemSchema = z.object({
  index:z.number(), guide:importGuideSchema,
  status:z.enum(['ready','existing','unmatched_product','ambiguous_product','conflict','invalid']),
  matchedProduct:importProductSchema.nullable(), candidates:z.array(importProductSchema),
  existingSlug:z.string().nullable(), messages:z.array(z.string()), warnings:z.array(z.string()),
});
export const importPreviewSchema = z.object({
  summary:z.object({ total:z.number(), ready:z.number(), existing:z.number(), unmatched:z.number(),
    invalid:z.number(), conflicts:z.number() }),
  items:z.array(importItemSchema),
});
export const importResultSchema = z.object({ created:z.array(z.string()), skipped:z.array(z.string()), warnings:z.array(z.string()), alreadyProcessed:z.boolean().default(false) });
export type ImportDocument = z.infer<typeof importDocumentSchema>;
export type ImportItem = z.infer<typeof importItemSchema>;
export type ImportPreview = z.infer<typeof importPreviewSchema>;
export type ImportResult = z.infer<typeof importResultSchema>;
export type ImportPreviewRequest = { document:ImportDocument; mappings:Record<string,string> };
export type ImportCommitRequest = ImportPreviewRequest & { selected:number[]; key:string };

export function parseImport(text: string): { document:ImportDocument } | { error:string } {
  try {
    const value:unknown = JSON.parse(text);
    const parsed = importDocumentSchema.safeParse(value);
    if (!parsed.success) return { error:'Use the version 1 guide document format with all required fields.' };
    if (parsed.data.schemaVersion !== 1 || !parsed.data.guides.length || parsed.data.guides.length > 100)
      return { error:'Use schemaVersion 1 with 1–100 guides.' };
    return { document:parsed.data };
  } catch { return { error:'Invalid JSON syntax. Check commas, quotes and brackets.' }; }
}
export function readySelection(preview: ImportPreview): number[] {
  return preview.items.filter(i => i.status === 'ready').map(i => i.index);
}
export function toggleSelection(selected:number[], index:number): number[] {
  return selected.includes(index) ? selected.filter(i => i !== index) : [...selected,index].sort((a,b) => a-b);
}
export function importFailure(status:number, code:string): { message:string; revalidate:boolean; refreshSession:boolean } {
  if (status === 409) return { message:'Some guides or products changed after preview. Revalidate your import before continuing.', revalidate:true, refreshSession:false };
  if (status === 403) return { message:'The session could not be verified. Refresh the session before retrying.', revalidate:false, refreshSession:true };
  if (status === 401) return { message:'Your session expired. Sign in again to continue.', revalidate:false, refreshSession:true };
  if (status === 503) return { message:'Import could not be confirmed because the database or service was temporarily unavailable. Your preview has been preserved. Retry safely.', revalidate:false, refreshSession:false };
  if (status === 422 || status === 400) return { message:'Check the import fields and revalidate before continuing.', revalidate:true, refreshSession:false };
  return { message: code === 'NETWORK_ERROR' ? 'The response was lost. Your preview is preserved. Retry safely.' : 'Import could not be confirmed. Your preview is preserved.', revalidate:false, refreshSession:false };
}
export function importAttempt(previous:{signature:string; key:string} | null, signature:string, newKey:() => string) {
  return previous?.signature === signature ? previous : { signature, key:newKey() };
}
