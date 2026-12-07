import {
    closestCorners,
    DndContext,
    type DragEndEvent,
    type DragOverEvent,
    DragOverlay,
    type DragStartEvent,
    KeyboardSensor,
    PointerSensor,
    type UniqueIdentifier,
    useDroppable,
    useSensor,
    useSensors,
} from '@dnd-kit/core';
import { arrayMove, SortableContext, sortableKeyboardCoordinates, useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { DueBadge, issueKey, LabelBadge, PriorityIcon, TypeBadge } from '@/components/IssueBadges';
import AppLayout from '@/layouts/AppLayout';
import type { Issue, Project, Status } from '@/types';

type BoardStatus = Status & { issues: Issue[] };
type Columns = Record<number, Issue[]>;

interface Props {
    project: Project & { statuses: BoardStatus[] };
}

export default function Board({ project }: Props) {
    const [columns, setColumns] = useState<Columns>(() => toColumns(project.statuses));
    const [active, setActive] = useState<Issue | null>(null);
    const sensors = useSensors(
        useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
        useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
    );

    useEffect(() => setColumns(toColumns(project.statuses)), [project.statuses]);

    function columnOf(id: UniqueIdentifier): number | undefined {
        if (typeof id === 'string') {
            return Number(id.replace('status-', ''));
        }

        return project.statuses
            .map((status) => status.id)
            .find((statusId) => columns[statusId].some((issue) => issue.id === id));
    }

    function handleDragStart({ active }: DragStartEvent) {
        setActive(
            Object.values(columns)
                .flat()
                .find((issue) => issue.id === active.id) ?? null,
        );
    }

    function handleDragOver({ active, over }: DragOverEvent) {
        const from = columnOf(active.id);
        const to = over ? columnOf(over.id) : undefined;

        if (from === undefined || to === undefined || from === to) {
            return;
        }

        setColumns((previous) => {
            const moving = previous[from].find((issue) => issue.id === active.id);

            if (!moving) {
                return previous;
            }

            const target = previous[to];
            const overIndex = target.findIndex((issue) => issue.id === over?.id);
            const index = overIndex >= 0 ? overIndex : target.length;

            return {
                ...previous,
                [from]: previous[from].filter((issue) => issue.id !== active.id),
                [to]: [...target.slice(0, index), { ...moving, status_id: to }, ...target.slice(index)],
            };
        });
    }

    function handleDragEnd({ active, over }: DragEndEvent) {
        setActive(null);

        const statusId = columnOf(active.id);

        if (!over || statusId === undefined) {
            return;
        }

        const issues = columns[statusId];
        const from = issues.findIndex((issue) => issue.id === active.id);
        const overIndex = issues.findIndex((issue) => issue.id === over.id);
        const to = overIndex >= 0 ? overIndex : from;

        setColumns({ ...columns, [statusId]: arrayMove(issues, from, to) });
        router.patch(
            `/issues/${active.id}/position`,
            { status_id: statusId, position: to },
            { preserveScroll: true, preserveState: true },
        );
    }

    return (
        <AppLayout
            title={project.name}
            project={project}
            tab="board"
            actions={
                <Link href={`/projects/${project.id}/issues/create`} className="btn btn-sm btn-primary">
                    Create issue
                </Link>
            }
        >
            <DndContext
                sensors={sensors}
                collisionDetection={closestCorners}
                onDragStart={handleDragStart}
                onDragOver={handleDragOver}
                onDragEnd={handleDragEnd}
                onDragCancel={() => {
                    setActive(null);
                    setColumns(toColumns(project.statuses));
                }}
            >
                <div className="flex h-full gap-4 overflow-x-auto pb-4">
                    {project.statuses.map((status) => (
                        <Column key={status.id} status={status} issues={columns[status.id] ?? []} project={project} />
                    ))}
                </div>

                <DragOverlay>{active && <Card issue={active} projectKey={project.key} />}</DragOverlay>
            </DndContext>
        </AppLayout>
    );
}

function Column({ status, issues, project }: { status: Status; issues: Issue[]; project: Project }) {
    const { setNodeRef } = useDroppable({ id: `status-${status.id}` });

    return (
        <section className="flex w-72 shrink-0 flex-col rounded-box bg-base-300/50">
            <header className="flex items-center justify-between px-3 py-2">
                <h2 className="text-sm font-semibold uppercase tracking-wide opacity-70">
                    {status.name} {status.is_done && '✓'}
                </h2>
                <span className="badge badge-sm">{issues.length}</span>
            </header>

            <SortableContext id={`status-${status.id}`} items={issues.map((issue) => issue.id)}>
                <div ref={setNodeRef} className="flex min-h-24 flex-1 flex-col gap-2 px-2 pb-2">
                    {issues.map((issue) => (
                        <SortableCard key={issue.id} issue={issue} projectKey={project.key} done={status.is_done} />
                    ))}
                </div>
            </SortableContext>
        </section>
    );
}

function SortableCard({ issue, projectKey, done }: { issue: Issue; projectKey: string; done: boolean }) {
    const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id: issue.id });

    return (
        <div
            ref={setNodeRef}
            style={{ transform: CSS.Transform.toString(transform), transition }}
            className={isDragging ? 'opacity-30' : ''}
            {...attributes}
            {...listeners}
        >
            <Card issue={issue} projectKey={projectKey} done={done} />
        </div>
    );
}

function Card({ issue, projectKey, done = false }: { issue: Issue; projectKey: string; done?: boolean }) {
    return (
        <Link
            href={`/issues/${issue.id}`}
            className="card card-sm block cursor-grab bg-base-100 shadow-sm hover:shadow-md active:cursor-grabbing"
        >
            <div className="card-body gap-2">
                <p className="text-sm font-medium">{issue.title}</p>
                {issue.parent && (
                    <span className="badge badge-sm badge-outline badge-secondary max-w-full truncate">
                        {issue.parent.title}
                    </span>
                )}
                {((issue.labels?.length ?? 0) > 0 || issue.due_on) && (
                    <div className="flex flex-wrap gap-1">
                        {issue.labels?.map((label) => (
                            <LabelBadge key={label.id} label={label} />
                        ))}
                        <DueBadge dueOn={issue.due_on} done={done} />
                    </div>
                )}
                <div className="flex items-center gap-2 text-xs">
                    <TypeBadge type={issue.issue_type} />
                    <span className="font-mono opacity-60">{issueKey(projectKey, issue.number)}</span>
                    <span className="ml-auto">
                        <PriorityIcon priority={issue.priority} />
                    </span>
                </div>
            </div>
        </Link>
    );
}

function toColumns(statuses: BoardStatus[]): Columns {
    return Object.fromEntries(statuses.map((status) => [status.id, status.issues]));
}
