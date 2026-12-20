import { queryPresentation } from '../motion/lifecycle';

export function QueryFeedback({ query, label }: { query: { data: unknown; isPending: boolean; isFetching: boolean; isError: boolean; isPlaceholderData?: boolean; refetch: () => unknown }; label: string }) {
  const state = queryPresentation(query);
  if (!state.previous && !state.refreshFailed) return null;
  return <p className="help query-feedback" role="status">{state.refreshFailed ? label + ' could not refresh. Showing the last available results. ' :
    label + ' is updating. Showing previous results. '}{state.refreshFailed && <button className="text-link" onClick={() => { void query.refetch(); }}>Retry</button>}</p>;
}
