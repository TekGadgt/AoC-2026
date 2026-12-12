import { Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import Answer from '@/components/Answer';
import Layout from '@/components/Layout';
import { stars } from '@/stars';

interface Props {
    day: number;
    title: string;
    lessonHtml: string | null;
    partsSolved: number;
    partOne: string | null;
    partTwo: string | null;
    inputStats: { lines: number; characters: number } | null;
    input: string | null;
    inputsHidden: boolean;
    previous: number | null;
    next: number | null;
}

export default function Show(props: Props) {
    // Keyed by day so spoilers hide again whenever you move to another day.
    const [revealedDay, setRevealedDay] = useState<number | null>(null);
    const revealed = revealedDay === props.day;
    const toggleSpoilers = () => setRevealedDay(revealed ? null : props.day);

    useKeyboardShortcuts(props.previous, props.next, toggleSpoilers);
    const [firstStar, secondStar] = stars(props);
    const freeStar = props.partsSolved === 1;

    return (
        <Layout title={`Day ${props.day}: ${props.title}`}>
            <nav className="mb-6 grid grid-cols-[1fr_auto_1fr] text-sm text-frost [&_a]:hover:text-gold">
                {props.previous ? <Link href={`/days/${props.previous}`}>← Day {props.previous}</Link> : <span />}
                <Link href="/">All days</Link>
                {props.next ? (
                    <Link href={`/days/${props.next}`} className="justify-self-end">
                        Day {props.next} →
                    </Link>
                ) : (
                    <span />
                )}
            </nav>

            <h1 className="font-serif text-5xl">
                <span className="text-holly">Day {props.day}:</span> {props.title}
            </h1>
            <a
                href={`https://adventofcode.com/2026/day/${props.day}`}
                target="_blank"
                rel="noreferrer"
                className="mt-2 inline-block text-sm text-gold underline-offset-4 hover:underline"
            >
                Read the puzzle on adventofcode.com ↗
            </a>

            <SpoilerToggle revealed={revealed} onToggle={toggleSpoilers} />

            <section className="mt-4 grid gap-4 sm:grid-cols-2">
                <Answer label="Part 1" value={props.partOne} earned={firstStar} hidden={!revealed} />
                <Answer
                    label="Part 2"
                    value={freeStar ? null : props.partTwo}
                    earned={secondStar}
                    hidden={!revealed}
                    note={freeStar ? 'no puzzle, the star comes with part 1' : undefined}
                />
            </section>
            <p className="mt-2 text-sm text-frost">
                Solver: <code>src/solutions/day{String(props.day).padStart(2, '0')}.rs</code> ({props.partsSolved} of 2
                parts registered). Run <code>laravel solve {props.day}</code> to recompute.
            </p>

            <InputPanel {...props} revealed={revealed} />

            {props.lessonHtml ? (
                <article className="lesson mt-10" dangerouslySetInnerHTML={{ __html: props.lessonHtml }} />
            ) : (
                <p className="mt-10 text-frost">No lesson written for this day yet.</p>
            )}
        </Layout>
    );
}

function SpoilerToggle({ revealed, onToggle }: { revealed: boolean; onToggle: () => void }) {
    return (
        <button
            type="button"
            onClick={onToggle}
            aria-pressed={revealed}
            className="mt-6 flex items-center gap-3 text-sm text-frost hover:text-snow"
        >
            <span
                className={`relative h-6 w-11 rounded-full border transition ${
                    revealed ? 'border-gold/60 bg-holly' : 'border-pine-700 bg-pine-900'
                }`}
            >
                <span
                    className={`absolute top-0.5 size-4.5 rounded-full bg-snow transition-all ${revealed ? 'left-5.5' : 'left-0.5'}`}
                />
            </span>
            {revealed ? 'Spoilers shown' : 'Spoilers hidden'}
            <kbd className="rounded border border-pine-700 px-1.5 font-mono text-xs">S</kbd>
        </button>
    );
}

function useKeyboardShortcuts(previous: number | null, next: number | null, toggleSpoilers: () => void) {
    useEffect(() => {
        function navigate(event: KeyboardEvent) {
            if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || isEditable(event.target)) {
                return;
            }

            if (event.key === 's') {
                toggleSpoilers();
                return;
            }

            const day = { ArrowLeft: previous, ArrowRight: next }[event.key];
            if (day) {
                event.preventDefault();
                router.visit(`/days/${day}`);
            }
        }

        window.addEventListener('keydown', navigate);
        return () => window.removeEventListener('keydown', navigate);
    }, [previous, next, toggleSpoilers]);
}

function isEditable(target: EventTarget | null): boolean {
    return target instanceof HTMLElement && (target.isContentEditable || target.matches('input, textarea, select'));
}

function InputPanel({ input, inputStats, inputsHidden, day, revealed }: Props & { revealed: boolean }) {
    if (inputStats === null) {
        return (
            <p className="mt-6 text-sm text-frost">
                No input stored. Run <code>laravel puzzle:fetch {day}</code>.
            </p>
        );
    }

    const summary = `Puzzle input: ${inputStats.lines.toLocaleString()} lines, ${inputStats.characters.toLocaleString()} characters`;

    if (inputsHidden || input === null) {
        return <p className="mt-6 text-sm text-frost">{summary} (hidden)</p>;
    }

    return (
        <details className="mt-6 rounded-lg border border-pine-700 bg-pine-900/80">
            <summary className="cursor-pointer px-4 py-3 text-sm text-frost">{summary}</summary>
            <pre
                className={`max-h-96 overflow-auto border-t border-pine-700 px-4 py-3 text-xs ${revealed ? '' : 'blur-sm select-none'}`}
                aria-hidden={!revealed}
            >
                {input}
            </pre>
        </details>
    );
}
