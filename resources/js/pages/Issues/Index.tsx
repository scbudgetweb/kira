import { Link, router } from '@inertiajs/react';

import { DueBadge, issueKey, label, LabelBadge, PriorityIcon, TypeBadge } from '@/components/IssueBadges';
import AppLayout from '@/layouts/AppLayout';
import { type Issue, type IssueType, issueTypes, type Label, type Project, type Status } from '@/types';

interface Props {
    project: Project;
    issues: Issue[];
    statuses: Status[];
    labels: Label[];
    filters: { issue_type: IssueType | null; status_id: number | null; label_id: number | null; q: string };
}

export default function Index({ project, issues, statuses, labels, filters }: Props) {
    function filter(changes: Partial<Props['filters']>) {
        const query = Object.fromEntries(
            Object.entries({ ...filters, ...changes }).filter(([, value]) => value !== null && value !== ''),
        );

        router.get(`/projects/${project.id}/issues`, query, { preserveState: true, replace: true });
    }

    return (
        <AppLayout
            title={project.name}
            project={project}
            tab="issues"
            actions={
                <Link href={`/projects/${project.id}/issues/create`} className="btn btn-sm btn-primary">
                    Create issue
                </Link>
            }
        >
            <div className="mb-4 flex flex-wrap gap-2">
                <input
                    type="search"
                    className="input input-sm w-64"
                    placeholder="Search titles…"
                    defaultValue={filters.q}
                    onKeyDown={(event) => event.key === 'Enter' && filter({ q: event.currentTarget.value })}
                />
                <select
                    className="select select-sm w-40"
                    value={filters.issue_type ?? ''}
                    onChange={(event) => filter({ issue_type: (event.target.value || null) as IssueType | null })}
                >
                    <option value="">All types</option>
                    {issueTypes.map((type) => (
                        <option key={type} value={type}>
                            {label(type)}
                        </option>
                    ))}
                </select>
                <select
                    className="select select-sm w-44"
                    value={filters.status_id ?? ''}
                    onChange={(event) => filter({ status_id: event.target.value ? Number(event.target.value) : null })}
                >
                    <option value="">All statuses</option>
                    {statuses.map((status) => (
                        <option key={status.id} value={status.id}>
                            {status.name}
                        </option>
                    ))}
                </select>
                {labels.length > 0 && (
                    <select
                        className="select select-sm w-44"
                        value={filters.label_id ?? ''}
                        onChange={(event) =>
                            filter({ label_id: event.target.value ? Number(event.target.value) : null })
                        }
                    >
                        <option value="">All labels</option>
                        {labels.map((item) => (
                            <option key={item.id} value={item.id}>
                                {item.name}
                            </option>
                        ))}
                    </select>
                )}
            </div>

            <div className="overflow-x-auto rounded-box bg-base-100 shadow-sm">
                <table className="table">
                    <thead>
                        <tr>
                            <th className="w-24">Key</th>
                            <th>Title</th>
                            <th>Type</th>
                            <th>Status</th>
                            <th>Priority</th>
                            <th>Due</th>
                            <th>Epic</th>
                        </tr>
                    </thead>
                    <tbody>
                        {issues.map((issue) => (
                            <tr
                                key={issue.id}
                                className="hover:bg-base-200 cursor-pointer"
                                onClick={() => router.visit(`/issues/${issue.id}`)}
                            >
                                <td className="font-mono text-sm opacity-70">{issueKey(project.key, issue.number)}</td>
                                <td>
                                    <Link href={`/issues/${issue.id}`} className="link-hover font-medium">
                                        {issue.title}
                                    </Link>
                                    {(issue.labels?.length ?? 0) > 0 && (
                                        <div className="mt-1 flex flex-wrap gap-1">
                                            {issue.labels?.map((item) => (
                                                <LabelBadge key={item.id} label={item} />
                                            ))}
                                        </div>
                                    )}
                                </td>
                                <td>
                                    <TypeBadge type={issue.issue_type} />
                                </td>
                                <td>
                                    <span
                                        className={`badge badge-sm ${issue.status?.is_done ? 'badge-soft badge-success' : ''}`}
                                    >
                                        {issue.status?.name}
                                    </span>
                                </td>
                                <td>
                                    <PriorityIcon priority={issue.priority} /> {label(issue.priority)}
                                </td>
                                <td>
                                    <DueBadge dueOn={issue.due_on} done={issue.status?.is_done ?? false} />
                                </td>
                                <td className="max-w-48 truncate text-sm">{issue.parent?.title}</td>
                            </tr>
                        ))}
                        {issues.length === 0 && (
                            <tr>
                                <td colSpan={7} className="py-8 text-center opacity-60">
                                    No issues found.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}
