export type ImageStatus = 'loading' | 'ready' | 'error';

/** Cached eager images can finish before the component attaches its handlers. */
export function readCachedImage(image: HTMLImageElement | null): ImageStatus | null {
  if (!image?.complete) return null;
  if (image.naturalWidth > 0) return 'ready';
  return image.loading !== 'lazy' && image.getAttribute('src') ? 'error' : null;
}
