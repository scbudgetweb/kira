import { Link, router } from '@inertiajs/react';

import Markdown from '@/components/Markdown';
import DocsLayout from '@/layouts/DocsLayout';
import type { Page, PageLink, Project } from '@/types';

interface Props {
    project: Project;
    pages: PageLink[];
    page: Page;
}

export default function Show({ project, pages, page }: Props) {
    const siblings = pages.filter((link) => link.parent_id === page.parent_id);
    const index = siblings.findIndex((link) => link.id === page.id);
    const subPages = pages.filter((link) => link.parent_id === page.id);

    function move(position: number) {
        router.patch(`/pages/${page.id}/position`, { position }, { preserveScroll: true });
    }

    function destroy() {
        const warning = subPages.length > 0 ? ' Its sub-pages will be deleted too.' : '';

        if (confirm(`Delete "${page.title}"?${warning}`)) {
            router.delete(`/pages/${page.id}`);
        }
    }

    return (
        <DocsLayout title={page.title} project={project} pages={pages} activeId={page.id}>
            <article className="card bg-base-100 shadow-sm">
                <div className="card-body">
                    <div className="flex flex-wrap items-start justify-between gap-2">
                        <h2 className="text-3xl font-semibold">{page.title}</h2>
                        <div className="flex flex-wrap gap-1">
                            <div className="join">
                                <button
                                    type="button"
                                    className="btn join-item btn-ghost btn-sm"
                                    disabled={index <= 0}
                                    onClick={() => move(index - 1)}
                                    aria-label="Move up"
                                >
                                    ↑
                                </button>
                                <button
                                    type="button"
                                    className="btn join-item btn-ghost btn-sm"
                                    disabled={index === siblings.length - 1}
                                    onClick={() => move(index + 1)}
                                    aria-label="Move down"
                                >
                                    ↓
                                </button>
                            </div>
                            <Link
                                href={`/projects/${project.id}/pages/create?parent_id=${page.id}`}
                                className="btn btn-ghost btn-sm"
                            >
                                Add sub-page
                            </Link>
                            <Link href={`/pages/${page.id}/edit`} className="btn btn-sm btn-primary">
                                Edit
                            </Link>
                            <button type="button" className="btn btn-ghost btn-sm text-error" onClick={destroy}>
                                Delete
                            </button>
                        </div>
                    </div>
                    <p className="text-xs opacity-50">Last updated {new Date(page.updated_at).toLocaleString()}</p>

                    {page.body.trim() ? (
                        <Markdown>{page.body}</Markdown>
                    ) : (
                        <p className="italic opacity-50">This page is empty.</p>
                    )}

                    {subPages.length > 0 && (
                        <div className="mt-6 border-t border-base-300 pt-4">
                            <h3 className="mb-2 text-sm font-semibold uppercase opacity-60">In this section</h3>
                            <ul className="grid gap-1">
                                {subPages.map((link) => (
                                    <li key={link.id}>
                                        <Link href={`/pages/${link.id}`} className="link link-hover">
                                            {link.title}
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}
                </div>
            </article>
        </DocsLayout>
    );
}
