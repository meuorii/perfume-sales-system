import { z } from 'zod';

export const businessForm=z.object({
  businessName:z.string().trim().min(1).max(120),
  contactNumber:z.string().trim().max(40),
  contactEmail:z.union([z.literal(''),z.email()]),
  businessAddress:z.string().trim().max(300),
});
export const receiptForm=z.object({
  receiptName:z.string().trim().max(120),
  receiptShowContacts:z.boolean(),
  receiptFooter:z.string().trim().max(500),
});
export const passwordForm=z.object({
  currentPassword:z.string().min(1),
  newPassword:z.string().refine(v=>[...v].length>=15&&[...v].length<=128,'Use 15–128 characters.'),
  confirmation:z.string(),
}).refine(v=>v.newPassword===v.confirmation,{path:['confirmation'],message:'Passwords must match.'});
