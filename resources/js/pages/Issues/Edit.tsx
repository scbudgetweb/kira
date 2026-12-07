import { Form, Link } from '@inertiajs/react';

import { issueKey } from '@/components/IssueBadges';
import IssueFields from '@/components/IssueFields';
import AppLayout from '@/layouts/AppLayout';
import type { Issue, Label, Project, Status } from '@/types';

interface Props {
    issue: Issue & { project: Project };
    statuses: Status[];
    epics: Issue[];
    labels: Label[];
}

export default function Edit({ issue, statuses, epics, labels }: Props) {
    const { project } = issue;

    return (
        <AppLayout title={`Edit ${issueKey(project.key, issue.number)}`} project={project}>
            <div className="card max-w-3xl bg-base-100 shadow-sm">
                <Form action={`/issues/${issue.id}`} method="put" className="card-body">
                    {({ errors, processing }) => (
                        <>
                            <IssueFields
                                issue={issue}
                                statuses={statuses}
                                epics={epics}
                                labels={labels}
                                projectKey={project.key}
                                errors={errors}
                            />
                            <div className="card-actions justify-end">
                                <Link href={`/issues/${issue.id}`} className="btn btn-ghost">
                                    Cancel
                                </Link>
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    Save
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
