import { Link, useForm } from '@inertiajs/react';
import { type ClipboardEvent, type FormEvent, useRef, useState } from 'react';

import { Field } from '@/components/IssueFields';
import Markdown from '@/components/Markdown';
import DocsLayout from '@/layouts/DocsLayout';
import type { Page, PageLink, Project } from '@/types';

interface Props {
    project: Project;
    pages: PageLink[];
    page: Page | null;
    parent_id: number | null;
}

export default function Edit({ project, pages, page, parent_id }: Props) {
    const form = useForm({
        title: page?.title ?? '',
        body: page?.body ?? '',
        parent_id: String(page?.parent_id ?? parent_id ?? ''),
    });
    const textarea = useRef<HTMLTextAreaElement>(null);
    const fileInput = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);
    const [uploadError, setUploadError] = useState<string | null>(null);
    const blocked = page ? descendantsOf(pages, page.id) : new Set<number>();

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, parent_id: data.parent_id === '' ? null : Number(data.parent_id) }));

        if (page) {
            form.put(`/pages/${page.id}`);
        } else {
            form.post(`/projects/${project.id}/pages`);
        }
    }

    async function upload(file: File) {
        setUploading(true);
        setUploadError(null);

        const data = new FormData();
        data.append('image', file);

        const response = await fetch(`/projects/${project.id}/page-images`, {
            method: 'POST',
            body: data,
            headers: { Accept: 'application/json', 'X-XSRF-TOKEN': xsrfToken() },
        });

        setUploading(false);

        if (!response.ok) {
            setUploadError('That image could not be uploaded. Use a PNG, JPG, GIF or WebP up to 5 MB.');
            return;
        }

        const { url } = (await response.json()) as { url: string };
        insert(`![${file.name.replace(/\.[^.]+$/, '')}](${url})`);
    }

    function insert(text: string) {
        const element = textarea.current;
        const start = element?.selectionStart ?? form.data.body.length;
        const end = element?.selectionEnd ?? start;
        const body = form.data.body;

        form.setData('body', `${body.slice(0, start)}${text}${body.slice(end)}`);
    }

    function handlePaste(event: ClipboardEvent<HTMLTextAreaElement>) {
        const image = Array.from(event.clipboardData.files).find((file) => file.type.startsWith('image/'));

        if (image) {
            event.preventDefault();
            void upload(image);
        }
    }

    return (
        <DocsLayout
            title={page ? `Edit ${page.title}` : 'New page'}
            project={project}
            pages={pages}
            activeId={page?.id}
        >
            <form onSubmit={submit} className="card bg-base-100 shadow-sm">
                <div className="card-body gap-4">
                    <div className="grid gap-4 sm:grid-cols-[1fr_16rem]">
                        <Field label="Title" error={form.errors.title}>
                            <input
                                className="input w-full"
                                value={form.data.title}
                                onChange={(event) => form.setData('title', event.target.value)}
                                autoFocus
                                required
                            />
                        </Field>
                        <Field label="Parent page" error={form.errors.parent_id}>
                            <select
                                className="select w-full"
                                value={form.data.parent_id}
                                onChange={(event) => form.setData('parent_id', event.target.value)}
                            >
                                <option value="">None (top level)</option>
                                {pages
                                    .filter((link) => link.id !== page?.id && !blocked.has(link.id))
                                    .map((link) => (
                                        <option key={link.id} value={link.id}>
                                            {link.title}
                                        </option>
                                    ))}
                            </select>
                        </Field>
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <p className="text-sm opacity-70">
                            Markdown: <code># Heading</code>, <code>**bold**</code>, <code>- list</code>,{' '}
                            <code>| tables |</code>, <code>```code```</code>. Paste an image to upload it. Issue keys
                            like <code>{project.key}-1</code> become links.
                        </p>
                        <button
                            type="button"
                            className="btn btn-sm"
                            disabled={uploading}
                            onClick={() => fileInput.current?.click()}
                        >
                            {uploading ? 'Uploading…' : 'Upload image'}
                        </button>
                        <input
                            ref={fileInput}
                            type="file"
                            accept="image/*"
                            className="hidden"
                            onChange={(event) => {
                                const file = event.target.files?.[0];
                                event.target.value = '';
                                if (file) void upload(file);
                            }}
                        />
                    </div>
                    {uploadError && <div className="alert alert-error">{uploadError}</div>}

                    <div className="grid gap-4 xl:grid-cols-2">
                        <Field label="Content" error={form.errors.body}>
                            <textarea
                                ref={textarea}
                                className="textarea min-h-[32rem] w-full font-mono text-sm"
                                value={form.data.body}
                                onChange={(event) => form.setData('body', event.target.value)}
                                onPaste={handlePaste}
                            />
                        </Field>
                        <fieldset className="fieldset">
                            <legend className="fieldset-legend">Preview</legend>
                            <div className="min-h-[32rem] rounded-field border border-base-300 p-4">
                                <Markdown>{form.data.body || '*Nothing to preview yet.*'}</Markdown>
                            </div>
                        </fieldset>
                    </div>

                    <div className="card-actions justify-end">
                        <Link
                            href={page ? `/pages/${page.id}` : `/projects/${project.id}/pages`}
                            className="btn btn-ghost"
                        >
                            Cancel
                        </Link>
                        <button type="submit" className="btn btn-primary" disabled={form.processing}>
                            {page ? 'Save' : 'Create page'}
                        </button>
                    </div>
                </div>
            </form>
        </DocsLayout>
    );
}

function descendantsOf(pages: PageLink[], id: number) {
    const found = new Set<number>();
    const queue = [id];

    while (queue.length > 0) {
        const current = queue.shift();

        for (const page of pages) {
            if (page.parent_id === current && !found.has(page.id)) {
                found.add(page.id);
                queue.push(page.id);
            }
        }
    }

    return found;
}

function xsrfToken() {
    const cookie = document.cookie.split('; ').find((part) => part.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.split('=')[1]) : '';
}
