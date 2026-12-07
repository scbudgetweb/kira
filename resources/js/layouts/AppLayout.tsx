import { Link, router, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import type { Appearance, ProjectLink, Settings, SharedProps } from '@/types';

type Tab = 'board' | 'issues' | 'docs' | 'settings';

interface Props {
    title: string;
    actions?: ReactNode;
    project?: ProjectLink;
    tab?: Tab;
    children: ReactNode;
}

export default function AppLayout({ title, actions, project, tab, children }: Props) {
    const page = usePage<SharedProps>();
    const { settings, projects } = page.props;
    const { success } = page.flash;

    const [search, setSearch] = useState('');
    const searchBox = useRef<HTMLInputElement>(null);
    const term = search.trim().toLowerCase();
    const issueKey = /^[a-z]+-\d+$/i.test(term) ? term.toUpperCase() : null;
    const matches = projects.filter(
        (link) => link.name.toLowerCase().includes(term) || link.key.toLowerCase().includes(term),
    );

    useEffect(() => {
        function focusSearch(event: KeyboardEvent) {
            const target = event.target as HTMLElement;
            if (event.key === '/' && !target.closest('input, textarea, select, [contenteditable]')) {
                event.preventDefault();
                searchBox.current?.focus();
            }
        }

        window.addEventListener('keydown', focusSearch);
        return () => window.removeEventListener('keydown', focusSearch);
    }, []);

    function openFirstMatch() {
        if (issueKey) {
            router.visit(`/browse/${issueKey}`);
        } else if (matches.length > 0) {
            router.visit(`/projects/${matches[0].id}`);
        } else {
            return;
        }
        setSearch('');
    }

    useEffect(() => {
        document.title = `${title} · ${settings.app_name}`;
    }, [settings.app_name, title]);

    useEffect(() => {
        const media = matchMedia('(prefers-color-scheme: dark)');
        const apply = () => {
            document.documentElement.dataset.theme = themeFor(settings, media.matches);
        };

        apply();
        media.addEventListener('change', apply);
        return () => media.removeEventListener('change', apply);
    }, [settings]);

    return (
        <div className="drawer lg:drawer-open">
            <input id="sidebar" type="checkbox" className="drawer-toggle" />

            <div className="drawer-content flex min-h-screen flex-col bg-base-200">
                <header className="navbar gap-2 border-b border-base-300 bg-base-100 px-4">
                    <label htmlFor="sidebar" className="btn btn-square btn-ghost lg:hidden" aria-label="Open menu">
                        ☰
                    </label>
                    <h1 className="flex-1 truncate text-lg font-semibold">{title}</h1>
                    {actions}
                    <AppearanceSwitch current={settings.appearance} />
                </header>

                {project && (
                    <div role="tablist" className="tabs tabs-border border-b border-base-300 bg-base-100 px-4">
                        <ProjectTab href={`/projects/${project.id}`} active={tab === 'board'}>
                            Board
                        </ProjectTab>
                        <ProjectTab href={`/projects/${project.id}/issues`} active={tab === 'issues'}>
                            Issues
                        </ProjectTab>
                        <ProjectTab href={`/projects/${project.id}/pages`} active={tab === 'docs'}>
                            Docs
                        </ProjectTab>
                        <ProjectTab href={`/projects/${project.id}/edit`} active={tab === 'settings'}>
                            Project settings
                        </ProjectTab>
                    </div>
                )}

                <main className="flex-1 p-4 lg:p-6">{children}</main>
            </div>

            <div className="drawer-side z-20">
                <label htmlFor="sidebar" className="drawer-overlay" aria-label="Close menu"></label>
                <aside className="flex min-h-full w-64 flex-col border-r border-base-300 bg-base-100">
                    <Link href="/" className="flex items-center gap-3 px-4 py-4">
                        {settings.logo_url ? (
                            <img src={settings.logo_url} alt="" className="h-8 w-8 rounded object-contain" />
                        ) : (
                            <span className="flex h-8 w-8 items-center justify-center rounded bg-primary font-bold text-primary-content">
                                {settings.app_name.charAt(0)}
                            </span>
                        )}
                        <span className="truncate text-lg font-semibold">{settings.app_name}</span>
                    </Link>

                    <div className="px-3 pb-2">
                        <label className="input input-sm w-full">
                            <span className="opacity-50" aria-hidden>
                                ⌕
                            </span>
                            <input
                                ref={searchBox}
                                type="search"
                                value={search}
                                onChange={(event) => setSearch(event.target.value)}
                                onKeyDown={(event) => {
                                    if (event.key === 'Enter') openFirstMatch();
                                    if (event.key === 'Escape') setSearch('');
                                }}
                                placeholder="Search projects or KEY-12"
                                aria-label="Search projects, or type an issue key"
                            />
                            <kbd className="kbd kbd-xs">/</kbd>
                        </label>
                    </div>

                    <ul className="menu w-full flex-1">
                        <li className="menu-title flex flex-row items-center justify-between">
                            <Link href="/projects">Projects</Link>
                            <Link href="/projects/create" className="btn btn-ghost btn-xs" aria-label="New project">
                                +
                            </Link>
                        </li>
                        {issueKey && (
                            <li>
                                <Link href={`/browse/${issueKey}`} onClick={() => setSearch('')}>
                                    Open issue <span className="font-mono">{issueKey}</span>
                                </Link>
                            </li>
                        )}
                        {matches.map((link) => (
                            <li key={link.id}>
                                <Link
                                    href={`/projects/${link.id}`}
                                    className={link.id === project?.id ? 'menu-active' : ''}
                                >
                                    <span className="badge badge-sm badge-ghost font-mono">{link.key}</span>
                                    <span className="truncate">{link.name}</span>
                                </Link>
                            </li>
                        ))}
                        {projects.length === 0 && <li className="px-4 py-2 text-sm opacity-60">No projects yet</li>}
                        {projects.length > 0 && matches.length === 0 && !issueKey && (
                            <li className="px-4 py-2 text-sm opacity-60">No matching projects</li>
                        )}
                    </ul>

                    <ul className="menu w-full border-t border-base-300">
                        <li>
                            <Link href="/settings" className={page.url.startsWith('/settings') ? 'menu-active' : ''}>
                                Settings
                            </Link>
                        </li>
                    </ul>
                </aside>
            </div>

            {typeof success === 'string' && (
                <div className="toast toast-end z-30">
                    <div key={success} className="alert alert-success">
                        {success}
                    </div>
                </div>
            )}
        </div>
    );
}

function ProjectTab({ href, active, children }: { href: string; active: boolean; children: ReactNode }) {
    return (
        <Link href={href} role="tab" className={`tab ${active ? 'tab-active' : ''}`}>
            {children}
        </Link>
    );
}

function themeFor(settings: Settings, prefersDark: boolean) {
    const dark = settings.appearance === 'dark' || (settings.appearance === 'system' && prefersDark);

    return dark ? settings.dark_theme : settings.theme;
}

const appearances: { value: Appearance; icon: string; label: string }[] = [
    { value: 'light', icon: '\u2600\uFE0E', label: 'Light' },
    { value: 'dark', icon: '☾', label: 'Dark' },
    { value: 'system', icon: '◐', label: 'System' },
];

function AppearanceSwitch({ current }: { current: Appearance }) {
    const selected = appearances.find(({ value }) => value === current) ?? appearances[0];

    function choose(appearance: Appearance) {
        (document.activeElement as HTMLElement | null)?.blur();
        router.put('/settings/appearance', { appearance }, { preserveScroll: true, preserveState: true });
    }

    return (
        <div className="dropdown dropdown-end">
            <div tabIndex={0} role="button" className="btn btn-ghost btn-sm" title={`Appearance: ${selected.label}`}>
                {selected.icon}
                <span className="text-xs opacity-60">▾</span>
            </div>
            <ul tabIndex={0} className="dropdown-content menu z-30 mt-2 w-36 rounded-box bg-base-100 p-1 shadow-md">
                {appearances.map(({ value, icon, label }) => (
                    <li key={value}>
                        <button
                            type="button"
                            className={current === value ? 'menu-active' : ''}
                            aria-pressed={current === value}
                            onClick={() => choose(value)}
                        >
                            <span className="w-4 text-center">{icon}</span>
                            {label}
                        </button>
                    </li>
                ))}
            </ul>
        </div>
    );
}
