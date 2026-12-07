import { Field } from '@/components/IssueFields';
import type { Project } from '@/types';

interface Props {
    project?: Project;
    errors: Record<string, string>;
}

export default function ProjectFields({ project, errors }: Props) {
    return (
        <div className="grid gap-4">
            <div className="grid gap-4 sm:grid-cols-[1fr_10rem]">
                <Field label="Name" error={errors.name}>
                    <input name="name" className="input w-full" defaultValue={project?.name} autoFocus required />
                </Field>
                <Field label="Key" error={errors.key}>
                    <input
                        name="key"
                        className="input w-full font-mono uppercase"
                        defaultValue={project?.key}
                        maxLength={10}
                        placeholder="KIRA"
                        required
                    />
                </Field>
            </div>
            <Field label="Description" error={errors.description}>
                <textarea name="description" className="textarea w-full" defaultValue={project?.description ?? ''} />
            </Field>
        </div>
    );
}
