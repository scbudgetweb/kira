import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Field } from '@/components/IssueFields';
import { label } from '@/components/IssueBadges';
import AppLayout from '@/layouts/AppLayout';
import type { SharedProps } from '@/types';

export default function Show({ themes, mcp_url }: { themes: string[]; mcp_url: string }) {
    const { settings } = usePage<SharedProps>().props;
    const command = `claude mcp add --scope user --transport http kira ${mcp_url}`;
    const [copied, setCopied] = useState(false);

    async function copyCommand() {
        await navigator.clipboard.writeText(command);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    }

    function removeLogo() {
        if (confirm('Remove the logo?')) {
            router.delete('/settings/logo', { preserveScroll: true });
        }
    }

    return (
        <AppLayout title="Settings">
            <div className="grid max-w-2xl gap-6">
                <section className="card bg-base-100 shadow-sm">
                    <Form action="/settings" method="put" className="card-body">
                        {({ errors, processing }) => (
                            <>
                                <h2 className="card-title">General</h2>
                                <Field label="App name" error={errors.app_name}>
                                    <input
                                        name="app_name"
                                        className="input w-full"
                                        defaultValue={settings.app_name}
                                        required
                                    />
                                </Field>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <Field label="Light theme" error={errors.theme}>
                                        <select name="theme" className="select w-full" defaultValue={settings.theme}>
                                            {themes.map((theme) => (
                                                <option key={theme} value={theme}>
                                                    {label(theme)}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label="Dark theme" error={errors.dark_theme}>
                                        <select
                                            name="dark_theme"
                                            className="select w-full"
                                            defaultValue={settings.dark_theme}
                                        >
                                            {themes.map((theme) => (
                                                <option key={theme} value={theme}>
                                                    {label(theme)}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                </div>
                                <p className="text-sm opacity-70">
                                    Switch between them with the ☀ ☾ ◐ buttons in the top bar. ◐ follows your computer's
                                    setting.
                                </p>
                                <div className="card-actions justify-end">
                                    <button type="submit" className="btn btn-primary" disabled={processing}>
                                        Save
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>

                <section className="card bg-base-100 shadow-sm">
                    <Form action="/settings/logo" method="post" resetOnSuccess className="card-body">
                        {({ errors, processing }) => (
                            <>
                                <h2 className="card-title">Logo</h2>
                                <div className="flex items-center gap-4">
                                    {settings.logo_url ? (
                                        <img
                                            src={settings.logo_url}
                                            alt="Current logo"
                                            className="h-16 w-16 rounded-box object-contain"
                                        />
                                    ) : (
                                        <span className="flex h-16 w-16 items-center justify-center rounded-box bg-primary text-2xl font-bold text-primary-content">
                                            {settings.app_name.charAt(0)}
                                        </span>
                                    )}
                                    <p className="text-sm opacity-70">
                                        PNG, JPG, GIF or WebP, up to 2 MB. Shown in the sidebar.
                                    </p>
                                </div>
                                <Field label="Upload a new logo" error={errors.logo}>
                                    <input type="file" name="logo" accept="image/*" className="file-input w-full" />
                                </Field>
                                <div className="card-actions justify-end">
                                    {settings.logo_url && (
                                        <button type="button" className="btn btn-ghost text-error" onClick={removeLogo}>
                                            Remove logo
                                        </button>
                                    )}
                                    <button type="submit" className="btn btn-primary" disabled={processing}>
                                        Upload
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>

                <section className="card bg-base-100 shadow-sm">
                    <div className="card-body">
                        <h2 className="card-title">Connect Claude Code</h2>
                        <p className="text-sm opacity-70">
                            Run this once in a terminal. Claude Code can then read and update your projects, issues and
                            docs from any folder while Kira is running.
                        </p>
                        <div className="join w-full">
                            <code className="join-item input w-full truncate font-mono text-sm">{command}</code>
                            <button type="button" className="btn join-item btn-primary" onClick={copyCommand}>
                                {copied ? 'Copied' : 'Copy'}
                            </button>
                        </div>
                        <p className="text-sm opacity-70">
                            Then ask Claude things like “track this plan in Kira” or “move KIRA-12 to Complete”.
                        </p>
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
