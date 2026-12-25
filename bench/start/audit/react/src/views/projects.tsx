import type { ViewProps } from '../app.tsx'
import { projects } from '../data.ts'
import { Panel } from '../ui/panel.tsx'
import { Table } from '../ui/table.tsx'
import { Toolbar } from '../ui/toolbar.tsx'

export const Projects = ({ notify }: ViewProps) => (
  <>
    <Toolbar
      actions={[
        { label: 'New project', main: true, run: () => notify('Project created') },
        { label: 'Import', run: () => notify('Import started') },
        { label: 'Export', run: () => notify('Export started') },
      ]}
    />
    <Panel flush>
      <Table
        rows={projects}
        rowKey={(p) => p.name}
        columns={[
          { title: 'Project', width: 178, cell: (p) => p.name },
          { title: 'Owner', width: 168, cell: (p) => p.owner },
          { title: 'Status', width: 110, cell: (p) => p.status },
          { title: 'Due', width: 146, align: 'right', cell: (p) => p.due },
        ]}
      />
    </Panel>
  </>
)
