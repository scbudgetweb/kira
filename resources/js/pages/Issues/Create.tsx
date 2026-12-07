import { Form, Link } from '@inertiajs/react';

import IssueFields from '@/components/IssueFields';
import AppLayout from '@/layouts/AppLayout';
import type { Issue, Label, Project, Status } from '@/types';

interface Props {
    project: Project;
    statuses: Status[];
    epics: Issue[];
    labels: Label[];
}

export default function Create({ project, statuses, epics, labels }: Props) {
    return (
        <AppLayout title="Create issue" project={project}>
            <div className="card max-w-3xl bg-base-100 shadow-sm">
                <Form action={`/projects/${project.id}/issues`} method="post" className="card-body">
                    {({ errors, processing }) => (
                        <>
                            <IssueFields
                                statuses={statuses}
                                epics={epics}
                                labels={labels}
                                projectKey={project.key}
                                errors={errors}
                            />
                            <div className="card-actions justify-end">
                                <Link href={`/projects/${project.id}`} className="btn btn-ghost">
                                    Cancel
                                </Link>
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    Create issue
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
