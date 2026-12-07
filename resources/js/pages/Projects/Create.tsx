import { Form } from '@inertiajs/react';

import ProjectFields from '@/components/ProjectFields';
import AppLayout from '@/layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout title="New project">
            <div className="card max-w-2xl bg-base-100 shadow-sm">
                <Form action="/projects" method="post" className="card-body">
                    {({ errors, processing }) => (
                        <>
                            <ProjectFields errors={errors} />
                            <p className="text-sm opacity-60">
                                New projects start with the statuses New, In Progress and Complete.
                            </p>
                            <div className="card-actions justify-end">
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    Create project
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
