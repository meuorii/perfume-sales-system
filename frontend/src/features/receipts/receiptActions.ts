import { receiptFilename } from './receiptData';

export function receiptUrl(id: string, extension: 'pdf' | 'png', part = 1): string {
  return '/api/v1/sales/' + encodeURIComponent(id) + '/receipt.' + extension
    + (extension === 'png' ? '?part=' + part : '');
}

export async function fetchReceiptFile(
  id: string, extension: 'pdf' | 'png', part: number, signal: AbortSignal,
  fetcher: typeof fetch = fetch,
): Promise<{ blob: Blob; parts: number }> {
  const response = await fetcher(receiptUrl(id, extension, part), { credentials: 'same-origin', signal });
  if (!response.ok) throw new Error(response.status === 401 ? 'Sign in again to export this receipt.' : 'Export failed. Please try again.');
  const type = response.headers.get('Content-Type')?.split(';')[0].trim();
  if (type !== (extension === 'pdf' ? 'application/pdf' : 'image/png')) throw new Error('The service returned an unexpected file.');
  const parts = Number(response.headers.get('X-Receipt-Parts') ?? 1);
  if (!Number.isSafeInteger(parts) || parts < 1 || part > parts) throw new Error('The export part information is invalid.');
  return { blob: await response.blob(), parts };
}

export function saveReceiptFile(blob: Blob, reference: string, extension: 'pdf' | 'png', part: number, parts: number) {
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = receiptFilename(reference, extension, extension === 'png' && parts > 1 ? part : undefined);
  document.body.append(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
}

// The isolated PDF frame contains only the authenticated receipt. Some browser
// PDF viewers require their own print control, so the dialog also offers Open PDF.
export async function printReceipt(id: string, signal: AbortSignal, host: HTMLElement): Promise<void> {
  const { blob } = await fetchReceiptFile(id, 'pdf', 1, signal);
  if (signal.aborted) return;
  const url = URL.createObjectURL(blob);
  return new Promise((resolve, reject) => {
    const frame = document.createElement('iframe');
    frame.title = 'Receipt print document';
    frame.className = 'receipt-print-frame';
    frame.setAttribute('aria-hidden', 'true');
    frame.tabIndex = -1;
    let timer: number;
    function cleanup() {
      window.clearTimeout(timer);
      signal.removeEventListener('abort', fail);
      frame.remove();
      URL.revokeObjectURL(url);
    }
    function fail() { cleanup(); reject(new Error('Printing is unavailable. Open the PDF and use its print control.')); }
    signal.addEventListener('abort', fail, { once: true });
    if (signal.aborted) { fail(); return; }
    timer = window.setTimeout(fail, 15_000);
    frame.onerror = fail;
    frame.onload = () => {
      window.clearTimeout(timer);
      try {
        const target = frame.contentWindow;
        if (!target) { fail(); return; }
        target.addEventListener('afterprint', cleanup, { once: true });
        target.focus();
        target.print();
        if (frame.isConnected) timer = window.setTimeout(cleanup, 120_000);
        resolve();
      } catch { fail(); }
    };
    frame.src = url;
    host.append(frame);
  });
}
