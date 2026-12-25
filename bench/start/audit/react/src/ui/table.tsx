import type { ReactNode } from 'react'

export interface Column<T> {
  title: string
  /** In pixels. Fixed, so that rows do not jump when the data changes. */
  width: number
  align?: 'right'
  cell: (row: T) => ReactNode
}

export interface TableProps<T> {
  columns: Column<T>[]
  rows: T[]
  rowKey: (row: T) => string
  /** Rows that are there but not in use step back. */
  inactive?: (row: T) => boolean
}

export function Table<T>({ columns, rows, rowKey, inactive }: TableProps<T>) {
  const side = (c: Column<T>) => (c.align === 'right' ? 'text-right' : 'text-left')
  return (
    <table className="table-fixed whitespace-nowrap" style={{ width: columns.reduce((sum, c) => sum + c.width, 0) }}>
      <thead>
        <tr className="border-b border-line">
          {columns.map((c) => (
            <th key={c.title} scope="col" style={{ width: c.width }} className={`h-10 px-3 font-medium ${side(c)}`}>
              {c.title}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((row) => (
          <tr key={rowKey(row)} className={`border-b border-line last:border-0 ${inactive?.(row) ? 'opacity-70' : ''}`}>
            {columns.map((c) => (
              <td key={c.title} className={`px-3 py-2 ${side(c)}`}>
                {c.cell(row)}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  )
}
