/** Query state is based on usable data so background errors keep the last result visible. */
export function queryPresentation(query: { data: unknown; isPending: boolean; isFetching: boolean; isError: boolean; isPlaceholderData?: boolean }) {
  const hasData = query.data !== undefined;
  return {
    loading: !hasData && query.isPending,
    failed: !hasData && query.isError,
    refreshing: hasData && query.isFetching,
    previous: hasData && Boolean(query.isPlaceholderData),
    refreshFailed: hasData && query.isError,
  };
}

export function shouldRevealContent(wasLoading: boolean, loading: boolean, reduced: boolean, reveal: boolean) {
  return wasLoading && !loading && !reduced && reveal;
}

export function shouldDrawChart(hasData: boolean, drawn: boolean, reduced: boolean) {
  return hasData && !drawn && !reduced;
}

export function entranceDelay(phase: 'heading' | 'toolbar' | 'card' | 'chart' | 'secondary' | 'recent', index = 0) {
  if (phase === 'card') return Math.min(120 + Math.max(0, index) * 60, 480);
  return { heading: 0, toolbar: 60, chart: 360, secondary: 420, recent: 480 }[phase];
}
