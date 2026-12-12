import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    children: ReactNode;
}

export const SITE_NAME = 'AoC 2026 Explorations';

const BULB_COLORS = ['text-holly', 'text-gold', 'text-emerald-400', 'text-sky-300'];

export default function Layout({ title, children }: Props) {
    return (
        <>
            <Head title={title === SITE_NAME ? title : `${title} · ${SITE_NAME}`} />
            <div className="snowfall far" aria-hidden />
            <div className="snowfall" aria-hidden />
            <div className="relative min-h-screen">
                <header className="border-b border-pine-700/60 bg-pine-900/70 backdrop-blur">
                    <div className="mx-auto flex max-w-4xl items-center justify-between px-4 py-4">
                        <Link href="/" className="font-serif text-3xl">
                            <span className="text-holly">❄</span> AoC <span className="text-gold">2026</span>{' '}
                            Explorations
                        </Link>
                        <span className="text-sm text-frost">Laravel for Rust</span>
                    </div>
                    <Lights />
                </header>
                <main className="mx-auto max-w-4xl px-4 py-8">{children}</main>
                <footer className="pb-10 text-center text-sm text-frost/70">
                    Solved with code, one door at a time. Puzzles by{' '}
                    <a href="https://adventofcode.com/2026" className="text-gold hover:underline">
                        Advent of Code
                    </a>
                    .
                </footer>
            </div>
        </>
    );
}

function Lights() {
    return (
        <div className="flex justify-between overflow-hidden px-2 pb-1" aria-hidden>
            {Array.from({ length: 32 }, (_, i) => (
                <span
                    key={i}
                    className={`bulb ${BULB_COLORS[i % BULB_COLORS.length]}`}
                    style={{ animationDelay: `${(i * 0.37) % 2.4}s`, marginTop: i % 2 ? 6 : 2 }}
                />
            ))}
        </div>
    );
}
