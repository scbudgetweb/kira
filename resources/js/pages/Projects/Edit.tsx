import { Form, router, usePage } from '@inertiajs/react';

import ProjectFields from '@/components/ProjectFields';
import AppLayout from '@/layouts/AppLayout';
import { LabelBadge } from '@/components/IssueBadges';
import type { Label, Project, Status } from '@/types';

interface Props {
    project: Project & { statuses: Status[] };
    labels: Label[];
}

export default function Edit({ project, labels }: Props) {
    const statusError = usePage().props.errors?.status;

    function move(status: Status, position: number) {
        router.patch(`/statuses/${status.id}/position`, { position }, { preserveScroll: true });
    }

    function destroyStatus(status: Status) {
        if (confirm(`Delete the "${status.name}" status?`)) {
            router.delete(`/statuses/${status.id}`, { preserveScroll: true });
        }
    }

    function destroyLabel(label: Label) {
        if (confirm(`Delete the "${label.name}" label? It's removed from ${label.issues_count ?? 0} issue(s).`)) {
            router.delete(`/labels/${label.id}`, { preserveScroll: true });
        }
    }

    function destroyProject() {
        if (confirm(`Delete ${project.name} and all of its issues? This can't be undone.`)) {
            router.delete(`/projects/${project.id}`);
        }
    }

    return (
        <AppLayout title={project.name} project={project} tab="settings">
            <div className="grid max-w-3xl gap-6">
                <section className="card bg-base-100 shadow-sm">
                    <Form action={`/projects/${project.id}`} method="put" className="card-body">
                        {({ errors, processing }) => (
                            <>
                                <h2 className="card-title">Details</h2>
                                <ProjectFields project={project} errors={errors} />
                                <div className="card-actions justify-end">
                                    <button type="submit" className="btn btn-primary" disabled={processing}>
                                        Save
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>

                <section className="card bg-base-100 shadow-sm">
                    <div className="card-body">
                        <h2 className="card-title">Statuses</h2>
                        <p className="text-sm opacity-70">
                            These are the board's columns, in order. Issues in a "done" status count as finished.
                        </p>
                        {typeof statusError === 'string' && <div className="alert alert-error">{statusError}</div>}

                        <ul className="divide-y divide-base-300">
                            {project.statuses.map((status, index) => (
                                <li key={status.id} className="flex flex-wrap items-center gap-2 py-2">
                                    <div className="join">
                                        <button
                                            type="button"
                                            className="btn join-item btn-ghost btn-xs"
                                            disabled={index === 0}
                                            onClick={() => move(status, index - 1)}
                                            aria-label="Move up"
                                        >
                                            ↑
                                        </button>
                                        <button
                                            type="button"
                                            className="btn join-item btn-ghost btn-xs"
                                            disabled={index === project.statuses.length - 1}
                                            onClick={() => move(status, index + 1)}
                                            aria-label="Move down"
                                        >
                                            ↓
                                        </button>
                                    </div>
                                    <Form
                                        action={`/statuses/${status.id}`}
                                        method="put"
                                        options={{ preserveScroll: true }}
                                        className="flex flex-1 flex-wrap items-center gap-2"
                                    >
                                        {({ processing, isDirty }) => (
                                            <>
                                                <input
                                                    name="name"
                                                    className="input input-sm flex-1"
                                                    defaultValue={status.name}
                                                    required
                                                />
                                                <label className="label text-sm">
                                                    <input
                                                        type="checkbox"
                                                        name="is_done"
                                                        value="1"
                                                        className="checkbox checkbox-sm"
                                                        defaultChecked={status.is_done}
                                                    />
                                                    Done
                                                </label>
                                                <span className="text-xs opacity-60">{status.issues_count} issues</span>
                                                <button
                                                    type="submit"
                                                    className="btn btn-sm"
                                                    disabled={processing || !isDirty}
                                                >
                                                    Save
                                                </button>
                                            </>
                                        )}
                                    </Form>
                                    <button
                                        type="button"
                                        className="btn btn-ghost btn-sm text-error"
                                        onClick={() => destroyStatus(status)}
                                    >
                                        Delete
                                    </button>
                                </li>
                            ))}
                        </ul>

                        <Form
                            action={`/projects/${project.id}/statuses`}
                            method="post"
                            options={{ preserveScroll: true }}
                            resetOnSuccess
                            className="flex flex-wrap items-center gap-2"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <input name="name" className="input input-sm flex-1" placeholder="New status" />
                                    <label className="label text-sm">
                                        <input
                                            type="checkbox"
                                            name="is_done"
                                            value="1"
                                            className="checkbox checkbox-sm"
                                        />
                                        Done
                                    </label>
                                    <button type="submit" className="btn btn-sm btn-primary" disabled={processing}>
                                        Add status
                                    </button>
                                    {errors.name && <p className="w-full text-sm text-error">{errors.name}</p>}
                                </>
                            )}
                        </Form>
                    </div>
                </section>

                <section className="card bg-base-100 shadow-sm">
                    <div className="card-body">
                        <h2 className="card-title">Labels</h2>
                        <p className="text-sm opacity-70">Labels are created by typing them on an issue.</p>
                        <ul className="divide-y divide-base-300">
                            {labels.map((label) => (
                                <li key={label.id} className="flex items-center gap-3 py-2">
                                    <LabelBadge label={label} />
                                    <a
                                        href={`/projects/${project.id}/issues?label_id=${label.id}`}
                                        className="link-hover flex-1 text-sm opacity-70"
                                    >
                                        {label.issues_count ?? 0} issue(s)
                                    </a>
                                    <button
                                        type="button"
                                        className="btn btn-ghost btn-xs text-error"
                                        onClick={() => destroyLabel(label)}
                                    >
                                        Delete
                                    </button>
                                </li>
                            ))}
                            {labels.length === 0 && <li className="py-2 text-sm opacity-60">No labels yet.</li>}
                        </ul>
                    </div>
                </section>

                <section className="card border border-error/30 bg-base-100 shadow-sm">
                    <div className="card-body">
                        <h2 className="card-title text-error">Delete project</h2>
                        <p className="text-sm opacity-70">This deletes the project, its statuses and all its issues.</p>
                        <div className="card-actions justify-end">
                            <button type="button" className="btn btn-error btn-outline" onClick={destroyProject}>
                                Delete project
                            </button>
                        </div>
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
