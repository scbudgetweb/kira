export type IssueType = 'epic' | 'story' | 'task' | 'bug';
export type Priority = 'lowest' | 'low' | 'medium' | 'high' | 'highest';

export type Appearance = 'light' | 'dark' | 'system';

export interface Settings {
    app_name: string;
    theme: string;
    dark_theme: string;
    appearance: Appearance;
    logo_url: string | null;
}

export interface ProjectLink {
    id: number;
    name: string;
    key: string;
}

export interface SharedProps {
    settings: Settings;
    projects: ProjectLink[];
    [key: string]: unknown;
}

export interface Project {
    id: number;
    name: string;
    key: string;
    description: string | null;
    next_number: number;
    issues_count?: number;
    statuses_count?: number;
}

export interface Status {
    id: number;
    project_id: number;
    name: string;
    position: number;
    is_done: boolean;
    issues_count?: number;
    issues?: Issue[];
}

export interface Issue {
    id: number;
    project_id: number;
    status_id: number;
    parent_id: number | null;
    number: number;
    issue_type: IssueType;
    title: string;
    description: string | null;
    priority: Priority;
    position: number;
    due_on: string | null;
    created_at: string;
    updated_at: string;
    project?: Project;
    status?: Status;
    parent?: Issue | null;
    children?: Issue[];
    labels?: Label[];
    comments?: Comment[];
    attachments?: Attachment[];
}

export interface Label {
    id: number;
    project_id: number;
    name: string;
    issues_count?: number;
}

export interface Comment {
    id: number;
    issue_id: number;
    body: string;
    created_at: string;
    updated_at: string;
}

export interface Attachment {
    id: number;
    issue_id: number;
    name: string;
    path: string;
    size: number;
    created_at: string;
}

export interface PageLink {
    id: number;
    parent_id: number | null;
    title: string;
}

export interface Page extends PageLink {
    project_id: number;
    body: string;
    position: number;
    created_at: string;
    updated_at: string;
}

export const issueTypes: IssueType[] = ['epic', 'story', 'task', 'bug'];
export const priorities: Priority[] = ['highest', 'high', 'medium', 'low', 'lowest'];
