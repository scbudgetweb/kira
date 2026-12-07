import type { IssueType, Label, Priority } from '@/types';

const typeStyles: Record<IssueType, string> = {
    epic: 'badge-secondary',
    story: 'badge-success',
    task: 'badge-info',
    bug: 'badge-error',
};

const priorityStyles: Record<Priority, string> = {
    highest: 'text-error',
    high: 'text-warning',
    medium: 'text-base-content/70',
    low: 'text-info',
    lowest: 'text-base-content/40',
};

const priorityArrows: Record<Priority, string> = {
    highest: '⇈',
    high: '↑',
    medium: '=',
    low: '↓',
    lowest: '⇊',
};

export function TypeBadge({ type }: { type: IssueType }) {
    return <span className={`badge badge-sm badge-soft capitalize ${typeStyles[type]}`}>{type}</span>;
}

export function PriorityIcon({ priority }: { priority: Priority }) {
    return (
        <span className={`font-bold ${priorityStyles[priority]}`} title={`${label(priority)} priority`}>
            {priorityArrows[priority]}
        </span>
    );
}

export function label(value: string) {
    return value.charAt(0).toUpperCase() + value.slice(1);
}

export function issueKey(projectKey: string, number: number) {
    return `${projectKey}-${number}`;
}

const labelStyles = [
    'badge-primary',
    'badge-secondary',
    'badge-accent',
    'badge-info',
    'badge-success',
    'badge-warning',
    'badge-error',
    'badge-neutral',
];

/** Each label name always gets the same colour, so there's nothing to configure. */
export function LabelBadge({ label: { name } }: { label: Pick<Label, 'name'> }) {
    let hash = 7;
    for (let index = 0; index < name.length; index++) {
        hash = (hash * 31 + name.charCodeAt(index)) >>> 0;
    }

    return <span className={`badge badge-sm badge-soft ${labelStyles[hash % labelStyles.length]}`}>{name}</span>;
}

export function DueBadge({ dueOn, done }: { dueOn: string | null; done: boolean }) {
    if (!dueOn) {
        return null;
    }

    const today = new Date().toLocaleDateString('en-CA');
    const style = done
        ? 'badge-ghost'
        : dueOn < today
          ? 'badge-soft badge-error'
          : dueOn === today
            ? 'badge-soft badge-warning'
            : 'badge-ghost';
    const text = new Date(`${dueOn}T00:00:00`).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });

    return (
        <span className={`badge badge-sm ${style}`} title={`Due ${dueOn}`}>
            Due {text}
        </span>
    );
}

export function fileSize(bytes: number) {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;

    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}
