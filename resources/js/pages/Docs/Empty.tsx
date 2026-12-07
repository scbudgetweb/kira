import { Link } from '@inertiajs/react';

import DocsLayout from '@/layouts/DocsLayout';
import type { PageLink, Project } from '@/types';

export default function Empty({ project, pages }: { project: Project; pages: PageLink[] }) {
    return (
        <DocsLayout title={`${project.name} docs`} project={project} pages={pages}>
            <div className="card bg-base-100 p-8 text-center shadow-sm">
                <h2 className="mb-2 text-lg font-semibold">No documentation yet</h2>
                <p className="mb-4 opacity-70">
                    A good place to start is an Overview page: what the application does, who it's for and how it's
                    built.
                </p>
                <Link href={`/projects/${project.id}/pages/create`} className="btn btn-primary mx-auto">
                    Write the first page
                </Link>
            </div>
        </DocsLayout>
    );
}
