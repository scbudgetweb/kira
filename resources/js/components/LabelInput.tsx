import { useState } from 'react';

import { LabelBadge } from '@/components/IssueBadges';
import type { Label } from '@/types';

/** Chips plus a text box. Enter or comma adds a label; the chosen names post as `labels[]`. */
export default function LabelInput({ initial, suggestions }: { initial: string[]; suggestions: Label[] }) {
    const [labels, setLabels] = useState(initial);
    const [text, setText] = useState('');
    const unused = suggestions.filter((label) => !labels.includes(label.name));

    function add(name: string) {
        const clean = name.trim();
        if (clean && !labels.includes(clean)) {
            setLabels([...labels, clean]);
        }
        setText('');
    }

    return (
        <div className="grid gap-2">
            <div className="input flex h-auto min-h-10 w-full flex-wrap items-center gap-1 py-1">
                {labels.map((name) => (
                    <span key={name} className="flex items-center">
                        <input type="hidden" name="labels[]" value={name} />
                        <LabelBadge label={{ name }} />
                        <button
                            type="button"
                            className="btn btn-ghost btn-xs px-1"
                            aria-label={`Remove ${name}`}
                            onClick={() => setLabels(labels.filter((label) => label !== name))}
                        >
                            ×
                        </button>
                    </span>
                ))}
                <input
                    value={text}
                    list="label-suggestions"
                    className="min-w-32 flex-1"
                    placeholder={labels.length ? '' : 'Type a label and press Enter'}
                    aria-label="Add a label"
                    onChange={(event) => setText(event.target.value)}
                    onKeyDown={(event) => {
                        if (event.key === 'Enter' || event.key === ',') {
                            event.preventDefault();
                            add(text);
                        } else if (event.key === 'Backspace' && !text) {
                            setLabels(labels.slice(0, -1));
                        }
                    }}
                    onBlur={() => add(text)}
                />
                <datalist id="label-suggestions">
                    {unused.map((label) => (
                        <option key={label.id} value={label.name} />
                    ))}
                </datalist>
            </div>
            {unused.length > 0 && (
                <div className="flex flex-wrap gap-1">
                    {unused.slice(0, 12).map((label) => (
                        <button
                            key={label.id}
                            type="button"
                            className="btn btn-ghost btn-xs"
                            onClick={() => add(label.name)}
                        >
                            + {label.name}
                        </button>
                    ))}
                </div>
            )}
        </div>
    );
}
