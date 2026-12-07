import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Project } from '@/types';

export default function Index({ projects }: { projects: Project[] }) {
    return (
        <AppLayout
            title="Projects"
            actions={
                <Link href="/projects/create" className="btn btn-sm btn-primary">
                    New project
                </Link>
            }
        >
            {projects.length === 0 ? (
                <div className="card bg-base-100 p-8 text-center">
                    <p className="mb-4">No projects yet.</p>
                    <Link href="/projects/create" className="btn btn-primary mx-auto">
                        Create your first project
                    </Link>
                </div>
            ) : (
                <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                    {projects.map((project) => (
                        <Link
                            key={project.id}
                            href={`/projects/${project.id}`}
                            className="card bg-base-100 shadow-sm transition hover:shadow-md"
                        >
                            <div className="card-body">
                                <div className="flex items-center gap-2">
                                    <span className="badge badge-ghost font-mono">{project.key}</span>
                                    <h2 className="card-title truncate">{project.name}</h2>
                                </div>
                                {project.description && (
                                    <p className="line-clamp-2 text-sm opacity-70">{project.description}</p>
                                )}
                                <p className="text-sm opacity-60">
                                    {project.issues_count} issues · {project.statuses_count} statuses
                                </p>
                            </div>
                        </Link>
                    ))}
                </div>
            )}
        </AppLayout>
    );
}
