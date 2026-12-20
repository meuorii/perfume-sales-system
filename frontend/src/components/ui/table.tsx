import { Fragment, useState, type ReactNode } from 'react';
import { flexRender, getCoreRowModel, getFilteredRowModel, getSortedRowModel, getPaginationRowModel, useReactTable, type ColumnDef, type SortingState, type PaginationState } from '@tanstack/react-table';
import { MagnifyingGlass, CaretUpDown, CaretUp, CaretDown, CaretRight } from '@phosphor-icons/react';
import { Field } from './controls';
import { EmptyState, Pagination, Skeleton } from './content';
import { Expansion } from '../motion/patterns';

function isNumeric(meta: unknown) {
  return typeof meta === 'object' && meta !== null && 'numeric' in meta && meta.numeric === true;
}
function stableRowId<T>(row: T, index: number) {
  if (typeof row === 'object' && row !== null) {
    if ('id' in row && typeof row.id === 'string') return row.id;
    if ('productId' in row && typeof row.productId === 'string') return row.productId;
  }
  return String(index);
}

export function UtilityTable<T>({ title, description, data, columns, search, onSearch, sorting, onSorting, toolbar, loading, error, pagination, onPagination, renderDetails, server = false, hideSearch = false }: {
  title: string; description?: string; data: T[]; columns: ColumnDef<T, unknown>[]; search: string; onSearch: (s: string) => void;
  sorting: SortingState; onSorting: (s: SortingState) => void; toolbar?: ReactNode; loading?: boolean; error?: string;
  pagination?: PaginationState; onPagination?: (s: PaginationState) => void; renderDetails?: (row: T) => ReactNode; server?: boolean; hideSearch?: boolean;
}) {
  const [expanded, setExpanded] = useState<string | null>(null);
  const table = useReactTable({ data, columns, manualFiltering: server, manualSorting: server, state: { sorting: server ? [] : sorting, globalFilter: search, ...(pagination ? { pagination } : {}) },
    onSortingChange: updater => onSorting(typeof updater === 'function' ? updater(sorting) : updater),
    getCoreRowModel: getCoreRowModel(), getSortedRowModel: getSortedRowModel(), getFilteredRowModel: getFilteredRowModel(),
    onGlobalFilterChange: onSearch, getRowId: stableRowId,
    ...(pagination && onPagination ? { getPaginationRowModel: getPaginationRowModel(), onPaginationChange: (updater: PaginationState | ((s: PaginationState) => PaginationState)) => onPagination(typeof updater === 'function' ? updater(pagination) : updater) } : {}) });
  return <section className="content-card table-card">
    <div className="table-toolbar"><div><h3>{title}</h3>{description && <p className="help">{description}</p>}</div>
      {!hideSearch && <Field label="Search table" placeholder="Search" prefix={<MagnifyingGlass size={18} />} value={search} onChange={e => onSearch(e.target.value)} />}{toolbar}</div>
    {loading ? <div className="table-loading" role="status" aria-label="Loading table"><Skeleton className="sk-line" /><Skeleton className="sk-line" /></div> :
      error ? <EmptyState title="Unable to show table" description={error} error /> :
        <div className="table-scroll"><table><thead>{table.getHeaderGroups().map(group => <tr key={group.id}>{group.headers.map(header =>
          <th key={header.id} className={isNumeric(header.column.columnDef.meta) ? 'align-right' : ''} aria-sort={header.column.getIsSorted() === 'asc' ? 'ascending' : header.column.getIsSorted() === 'desc' ? 'descending' : undefined}>
            {header.isPlaceholder ? null : !server && header.column.getCanSort() ? <button onClick={header.column.getToggleSortingHandler()} className="sort-button">
              {flexRender(header.column.columnDef.header, header.getContext())}
              {header.column.getIsSorted() === 'asc' ? <CaretUp size={15} /> : header.column.getIsSorted() === 'desc' ? <CaretDown size={15} /> : <CaretUpDown size={15} />}
            </button> : flexRender(header.column.columnDef.header, header.getContext())}
          </th>)}{renderDetails && <th><span className="sr-only">Details</span></th>}</tr>)}</thead><tbody>
          {table.getRowModel().rows.map(row => <Fragment key={row.id}><tr>
            {row.getVisibleCells().map(cell => <td key={cell.id} className={isNumeric(cell.column.columnDef.meta) ? 'align-right numeric' : ''}>
              {flexRender(cell.column.columnDef.cell, cell.getContext())}
            </td>)}
            {renderDetails && <td><button className="sort-button" aria-label="Toggle row details" aria-expanded={expanded === row.id} onClick={() => setExpanded(expanded === row.id ? null : row.id)}><CaretRight size={18} /></button></td>}
          </tr>{renderDetails && expanded === row.id && <tr><td colSpan={row.getVisibleCells().length + 1}><Expansion open>{renderDetails(row.original)}</Expansion></td></tr>}</Fragment>)}
        </tbody></table>
          {table.getRowModel().rows.length === 0 && <EmptyState title={search ? 'No results' : 'No records'} description={search ? 'Try another search term.' : 'There is no data to display.'} />}
        </div>}
    {pagination && onPagination && !loading && !error && <div className="table-pagination"><Pagination page={pagination.pageIndex + 1} total={table.getPageCount()} onChange={page => onPagination({ ...pagination, pageIndex: page - 1 })} /></div>}
  </section>;
}

