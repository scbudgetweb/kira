import { Link, usePage } from '@inertiajs/react';
import type { Root } from 'mdast';
import { findAndReplace } from 'mdast-util-find-and-replace';
import { useMemo } from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';

import type { SharedProps } from '@/types';

export default function Markdown({ children }: { children: string }) {
    const { projects } = usePage<SharedProps>().props;
    const keys = useMemo(() => projects.map((project) => project.key), [projects]);

    return (
        <div className="prose max-w-none prose-img:rounded-box prose-pre:bg-base-300 prose-pre:text-base-content">
            <ReactMarkdown
                remarkPlugins={[remarkGfm, [issueLinks, keys]]}
                components={{
                    a({ node: _node, href = '', children, ...rest }) {
                        return href.startsWith('/') ? (
                            <Link href={href}>{children}</Link>
                        ) : (
                            <a href={href} target="_blank" rel="noreferrer" {...rest}>
                                {children}
                            </a>
                        );
                    },
                }}
            >
                {children}
            </ReactMarkdown>
        </div>
    );
}

function issueLinks(keys: string[]) {
    return (tree: Root) => {
        if (keys.length === 0) {
            return;
        }

        const pattern = new RegExp(`\\b(${keys.join('|')})-(\\d+)\\b`, 'g');

        findAndReplace(tree, [
            pattern,
            (value: string) => ({ type: 'link', url: `/browse/${value}`, children: [{ type: 'text', value }] }),
        ]);
    };
}
