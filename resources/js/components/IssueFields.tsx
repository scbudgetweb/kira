import { label } from '@/components/IssueBadges';
import LabelInput from '@/components/LabelInput';
import { type Issue, issueTypes, type Label, priorities, type Status } from '@/types';

interface Props {
    issue?: Issue;
    statuses: Status[];
    epics: Issue[];
    labels: Label[];
    projectKey: string;
    errors: Record<string, string>;
    defaultStatusId?: number;
}

export default function IssueFields({ issue, statuses, epics, labels, projectKey, errors, defaultStatusId }: Props) {
    return (
        <div className="grid gap-4">
            <Field label="Title" error={errors.title}>
                <input name="title" className="input w-full" defaultValue={issue?.title} autoFocus required />
            </Field>

            <div className="grid gap-4 sm:grid-cols-3">
                <Field label="Type" error={errors.issue_type}>
                    <select name="issue_type" className="select w-full" defaultValue={issue?.issue_type ?? 'task'}>
                        {issueTypes.map((type) => (
                            <option key={type} value={type}>
                                {label(type)}
                            </option>
                        ))}
                    </select>
                </Field>

                <Field label="Status" error={errors.status_id}>
                    <select
                        name="status_id"
                        className="select w-full"
                        defaultValue={issue?.status_id ?? defaultStatusId ?? statuses[0]?.id}
                    >
                        {statuses.map((status) => (
                            <option key={status.id} value={status.id}>
                                {status.name}
                            </option>
                        ))}
                    </select>
                </Field>

                <Field label="Priority" error={errors.priority}>
                    <select name="priority" className="select w-full" defaultValue={issue?.priority ?? 'medium'}>
                        {priorities.map((priority) => (
                            <option key={priority} value={priority}>
                                {label(priority)}
                            </option>
                        ))}
                    </select>
                </Field>
            </div>

            <div className="grid gap-4 sm:grid-cols-[2fr_1fr]">
                <Field label="Epic" error={errors.parent_id}>
                    <select name="parent_id" className="select w-full" defaultValue={issue?.parent_id ?? ''}>
                        <option value="">None</option>
                        {epics.map((epic) => (
                            <option key={epic.id} value={epic.id}>
                                {projectKey}-{epic.number} {epic.title}
                            </option>
                        ))}
                    </select>
                </Field>

                <Field label="Due date" error={errors.due_on}>
                    <input type="date" name="due_on" className="input w-full" defaultValue={issue?.due_on ?? ''} />
                </Field>
            </div>

            <Field
                label="Labels"
                error={errors.labels ?? Object.entries(errors).find(([key]) => key.startsWith('labels'))?.[1]}
            >
                <LabelInput initial={issue?.labels?.map((label) => label.name) ?? []} suggestions={labels} />
            </Field>

            <Field label="Description (Markdown)" error={errors.description}>
                <textarea
                    name="description"
                    className="textarea min-h-48 w-full"
                    defaultValue={issue?.description ?? ''}
                />
            </Field>
        </div>
    );
}

export function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <fieldset className="fieldset">
            <legend className="fieldset-legend">{label}</legend>
            {children}
            {error && <p className="label text-error">{error}</p>}
        </fieldset>
    );
}
