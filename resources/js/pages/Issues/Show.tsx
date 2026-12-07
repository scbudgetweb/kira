import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { DueBadge, fileSize, issueKey, label, LabelBadge, PriorityIcon, TypeBadge } from '@/components/IssueBadges';
import Markdown from '@/components/Markdown';
import AppLayout from '@/layouts/AppLayout';
import type { Attachment, Comment, Issue, Label, Project, Status } from '@/types';

interface Props {
    issue: Omit<Issue, 'children'> & {
        project: Project;
        status: Status;
        parent: Issue | null;
        children: (Issue & { status: Status })[];
        labels: Label[];
        comments: Comment[];
        attachments: Attachment[];
    };
}

export default function Show({ issue }: Props) {
    const { project } = issue;
    const key = issueKey(project.key, issue.number);
    const done = issue.children.filter((child) => child.status.is_done).length;

    function destroy() {
        if (confirm(`Delete ${key}?`)) {
            router.delete(`/issues/${issue.id}`);
        }
    }

    return (
        <AppLayout
            title={`${key} ${issue.title}`}
            project={project}
            actions={
                <div className="flex gap-2">
                    <Link href={`/issues/${issue.id}/edit`} className="btn btn-sm btn-primary">
                        Edit
                    </Link>
                    <button type="button" className="btn btn-sm btn-ghost text-error" onClick={destroy}>
                        Delete
                    </button>
                </div>
            }
        >
            <div className="grid gap-6 lg:grid-cols-[1fr_18rem]">
                <div className="grid content-start gap-6">
                    <section className="card bg-base-100 shadow-sm">
                        <div className="card-body">
                            <div className="breadcrumbs text-sm">
                                <ul>
                                    <li>
                                        <Link href={`/projects/${project.id}`}>{project.name}</Link>
                                    </li>
                                    {issue.parent && (
                                        <li>
                                            <Link href={`/issues/${issue.parent.id}`}>
                                                {issueKey(project.key, issue.parent.number)} {issue.parent.title}
                                            </Link>
                                        </li>
                                    )}
                                    <li>{key}</li>
                                </ul>
                            </div>
                            <h2 className="text-2xl font-semibold">{issue.title}</h2>
                            {issue.description ? (
                                <Markdown>{issue.description}</Markdown>
                            ) : (
                                <p className="italic opacity-50">No description.</p>
                            )}
                        </div>
                    </section>

                    {issue.issue_type === 'epic' && (
                        <section className="card bg-base-100 shadow-sm">
                            <div className="card-body">
                                <div className="flex items-center justify-between">
                                    <h3 className="card-title">Issues in this epic</h3>
                                    <span className="text-sm opacity-70">
                                        {done} of {issue.children.length} done
                                    </span>
                                </div>
                                {issue.children.length > 0 && (
                                    <progress
                                        className="progress progress-success"
                                        value={done}
                                        max={issue.children.length}
                                    ></progress>
                                )}
                                <ul className="divide-y divide-base-300">
                                    {issue.children.map((child) => (
                                        <li key={child.id} className="flex items-center gap-3 py-2">
                                            <TypeBadge type={child.issue_type} />
                                            <span className="font-mono text-sm opacity-60">
                                                {issueKey(project.key, child.number)}
                                            </span>
                                            <Link href={`/issues/${child.id}`} className="link-hover flex-1 truncate">
                                                {child.title}
                                            </Link>
                                            <span className="badge badge-sm">{child.status.name}</span>
                                        </li>
                                    ))}
                                    {issue.children.length === 0 && (
                                        <li className="py-2 text-sm opacity-60">
                                            No issues yet. Pick this epic when creating or editing an issue.
                                        </li>
                                    )}
                                </ul>
                            </div>
                        </section>
                    )}

                    <Attachments issue={issue} />
                    <Comments issue={issue} />
                </div>

                <aside className="card content-start bg-base-100 shadow-sm">
                    <dl className="card-body grid grid-cols-[6rem_1fr] content-start items-center gap-3 text-sm">
                        <dt className="opacity-60">Type</dt>
                        <dd>
                            <TypeBadge type={issue.issue_type} />
                        </dd>
                        <dt className="opacity-60">Status</dt>
                        <dd>
                            <span
                                className={`badge badge-sm ${issue.status.is_done ? 'badge-soft badge-success' : ''}`}
                            >
                                {issue.status.name}
                            </span>
                        </dd>
                        <dt className="opacity-60">Priority</dt>
                        <dd>
                            <PriorityIcon priority={issue.priority} /> {label(issue.priority)}
                        </dd>
                        <dt className="opacity-60">Due</dt>
                        <dd>
                            {issue.due_on ? (
                                <DueBadge dueOn={issue.due_on} done={issue.status.is_done} />
                            ) : (
                                <span className="opacity-50">None</span>
                            )}
                        </dd>
                        <dt className="opacity-60">Labels</dt>
                        <dd className="flex flex-wrap gap-1">
                            {issue.labels.map((item) => (
                                <Link key={item.id} href={`/projects/${project.id}/issues?label_id=${item.id}`}>
                                    <LabelBadge label={item} />
                                </Link>
                            ))}
                            {issue.labels.length === 0 && <span className="opacity-50">None</span>}
                        </dd>
                        <dt className="opacity-60">Created</dt>
                        <dd>{new Date(issue.created_at).toLocaleString()}</dd>
                        <dt className="opacity-60">Updated</dt>
                        <dd>{new Date(issue.updated_at).toLocaleString()}</dd>
                    </dl>
                </aside>
            </div>
        </AppLayout>
    );
}

function Attachments({ issue }: { issue: Props['issue'] }) {
    function destroy(attachment: Attachment) {
        if (confirm(`Delete ${attachment.name}?`)) {
            router.delete(`/attachments/${attachment.id}`, { preserveScroll: true });
        }
    }

    return (
        <section className="card bg-base-100 shadow-sm">
            <div className="card-body">
                <h3 className="card-title">Attachments</h3>
                {issue.attachments.length > 0 && (
                    <ul className="divide-y divide-base-300">
                        {issue.attachments.map((attachment) => (
                            <li key={attachment.id} className="flex items-center gap-3 py-2">
                                <a href={`/attachments/${attachment.id}`} className="link-hover flex-1 truncate">
                                    {attachment.name}
                                </a>
                                <span className="text-sm opacity-60">{fileSize(attachment.size)}</span>
                                <button
                                    type="button"
                                    className="btn btn-ghost btn-xs text-error"
                                    onClick={() => destroy(attachment)}
                                >
                                    Delete
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
                <Form
                    action={`/issues/${issue.id}/attachments`}
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="flex flex-wrap items-center gap-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="file" name="file" className="file-input file-input-sm flex-1" required />
                            <button type="submit" className="btn btn-sm" disabled={processing}>
                                Attach
                            </button>
                            <span className="w-full text-xs opacity-60">Any file up to 10 MB.</span>
                            {errors.file && <p className="w-full text-sm text-error">{errors.file}</p>}
                        </>
                    )}
                </Form>
            </div>
        </section>
    );
}

function Comments({ issue }: { issue: Props['issue'] }) {
    const [editing, setEditing] = useState<number | null>(null);

    function destroy(comment: Comment) {
        if (confirm('Delete this comment?')) {
            router.delete(`/comments/${comment.id}`, { preserveScroll: true });
        }
    }

    return (
        <section className="card bg-base-100 shadow-sm">
            <div className="card-body">
                <h3 className="card-title">Comments</h3>
                <ul className="grid gap-4">
                    {issue.comments.map((comment) => (
                        <li key={comment.id} className="rounded-box border border-base-300 p-4">
                            <div className="mb-2 flex items-center gap-2 text-xs opacity-60">
                                <span className="flex-1">{new Date(comment.created_at).toLocaleString()}</span>
                                <button
                                    type="button"
                                    className="btn btn-ghost btn-xs"
                                    onClick={() => setEditing(comment.id)}
                                >
                                    Edit
                                </button>
                                <button
                                    type="button"
                                    className="btn btn-ghost btn-xs text-error"
                                    onClick={() => destroy(comment)}
                                >
                                    Delete
                                </button>
                            </div>
                            {editing === comment.id ? (
                                <Form
                                    action={`/comments/${comment.id}`}
                                    method="put"
                                    options={{ preserveScroll: true }}
                                    onSuccess={() => setEditing(null)}
                                    className="grid gap-2"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            <textarea
                                                name="body"
                                                className="textarea min-h-24 w-full"
                                                defaultValue={comment.body}
                                                autoFocus
                                            />
                                            {errors.body && <p className="text-sm text-error">{errors.body}</p>}
                                            <div className="flex justify-end gap-2">
                                                <button
                                                    type="button"
                                                    className="btn btn-ghost btn-sm"
                                                    onClick={() => setEditing(null)}
                                                >
                                                    Cancel
                                                </button>
                                                <button
                                                    type="submit"
                                                    className="btn btn-primary btn-sm"
                                                    disabled={processing}
                                                >
                                                    Save
                                                </button>
                                            </div>
                                        </>
                                    )}
                                </Form>
                            ) : (
                                <Markdown>{comment.body}</Markdown>
                            )}
                        </li>
                    ))}
                    {issue.comments.length === 0 && <li className="text-sm opacity-60">No comments yet.</li>}
                </ul>
                <Form
                    action={`/issues/${issue.id}/comments`}
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="grid gap-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <textarea
                                name="body"
                                className="textarea min-h-24 w-full"
                                placeholder="Add a comment (Markdown)…"
                                required
                            />
                            {errors.body && <p className="text-sm text-error">{errors.body}</p>}
                            <div className="flex justify-end">
                                <button type="submit" className="btn btn-primary btn-sm" disabled={processing}>
                                    Comment
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </section>
    );
}
