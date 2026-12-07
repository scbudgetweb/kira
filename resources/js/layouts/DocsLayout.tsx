import { Link } from '@inertiajs/react';
import { type ReactNode, useRef } from 'react';

import AppLayout from '@/layouts/AppLayout';
import type { PageLink, Project } from '@/types';

interface Props {
    title: string;
    project: Project;
    pages: PageLink[];
    activeId?: number;
    actions?: ReactNode;
    children: ReactNode;
}

export default function DocsLayout({ title, project, pages, activeId, actions, children }: Props) {
    const dialog = useRef<HTMLDialogElement>(null);
    const exportUrl = `/projects/${project.id}/docs/export`;

    return (
        <AppLayout
            title={title}
            project={project}
            tab="docs"
            actions={
                <div className="flex gap-2">
                    {actions}
                    <button type="button" className="btn btn-sm" onClick={() => dialog.current?.showModal()}>
                        Download docs
                    </button>
                    <Link href={`/projects/${project.id}/pages/create`} className="btn btn-sm btn-primary">
                        New page
                    </Link>
                </div>
            }
        >
            <div className="grid gap-6 lg:grid-cols-[16rem_1fr]">
                <nav className="rounded-box bg-base-100 p-2 shadow-sm lg:self-start">
                    {pages.length === 0 ? (
                        <p className="p-2 text-sm opacity-60">No pages yet.</p>
                    ) : (
                        <Tree pages={pages} parentId={null} activeId={activeId} />
                    )}
                </nav>
                <div className="min-w-0">{children}</div>
            </div>

            <dialog ref={dialog} className="modal">
                <div className="modal-box">
                    <h3 className="text-lg font-semibold">Download {project.name} docs</h3>
                    <div className="mt-4 grid gap-3">
                        <a
                            href={`${exportUrl}?format=markdown`}
                            className="card border border-base-300 hover:bg-base-200"
                        >
                            <div className="card-body p-4">
                                <h4 className="font-medium">Single Markdown file</h4>
                                <p className="text-sm opacity-70">
                                    Every page in one <code>{project.key}-docs.md</code>, with a table of contents. Good
                                    for sending to investors.
                                </p>
                            </div>
                        </a>
                        <a href={`${exportUrl}?format=zip`} className="card border border-base-300 hover:bg-base-200">
                            <div className="card-body p-4">
                                <h4 className="font-medium">Folder of Markdown files</h4>
                                <p className="text-sm opacity-70">
                                    A zip with one file per page, folders for sub-pages and the images included. Good
                                    for committing to the repository's <code>docs/</code> folder.
                                </p>
                            </div>
                        </a>
                    </div>
                    <div className="modal-action">
                        <form method="dialog">
                            <button className="btn">Close</button>
                        </form>
                    </div>
                </div>
                <form method="dialog" className="modal-backdrop">
                    <button>close</button>
                </form>
            </dialog>
        </AppLayout>
    );
}

function Tree({ pages, parentId, activeId }: { pages: PageLink[]; parentId: number | null; activeId?: number }) {
    const children = pages.filter((page) => page.parent_id === parentId);

    return (
        <ul className="menu w-full p-0">
            {children.map((page) => (
                <li key={page.id}>
                    <Link href={`/pages/${page.id}`} className={page.id === activeId ? 'menu-active' : ''}>
                        <span className="truncate">{page.title}</span>
                    </Link>
                    {pages.some((child) => child.parent_id === page.id) && (
                        <Tree pages={pages} parentId={page.id} activeId={activeId} />
                    )}
                </li>
            ))}
        </ul>
    );
}
