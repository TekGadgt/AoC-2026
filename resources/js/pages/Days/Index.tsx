import { Link } from '@inertiajs/react';

import Layout, { SITE_NAME } from '@/components/Layout';
import { stars } from '@/stars';

interface DaySummary {
    day: number;
    title: string;
    partsSolved: number;
    partOne: string | null;
    partTwo: string | null;
}

interface Props {
    days: DaySummary[];
}

export default function Index({ days }: Props) {
    const earned = days.flatMap(stars).filter(Boolean).length;

    return (
        <Layout title={SITE_NAME}>
            <section className="mb-8">
                <h1 className="font-serif text-5xl">My solutions and lessons</h1>
                <p className="mt-3 text-frost">
                    Every answer here came from running the Rust solvers in <code>src/solutions</code>. Each day has a
                    lesson on the algorithm it needed and the Rust it teaches.
                </p>
                <p className="mt-3 font-mono text-gold">
                    ★ {earned} of {days.length * 2} stars collected
                </p>
            </section>

            <ol className="grid auto-rows-[11rem] grid-cols-2 gap-4 sm:grid-cols-3 md:grid-cols-4">
                {days.map((day) => (
                    <li key={day.day} className={SPANS[day.day] ?? ''}>
                        <Door day={day} />
                    </li>
                ))}
            </ol>
        </Layout>
    );
}

// Uneven door sizes, like a real advent calendar; on four columns these tile into a 4×4 block.
const SPANS: Record<number, string> = {
    1: 'md:col-span-2',
    5: 'md:row-span-2',
    9: 'md:col-span-2',
    12: 'md:col-span-2',
};

interface Paper {
    background: string;
    ribbon: string;
}

const PAPERS: Paper[] = [
    {
        background: 'repeating-linear-gradient(45deg, #9e2b25 0 14px, #b8382f 14px 28px)',
        ribbon: '#f0c24b',
    },
    {
        background: 'radial-gradient(circle, #f7f2e8 2px, transparent 2.5px) 0 0 / 18px 18px, #1f5a3e',
        ribbon: '#e0483e',
    },
    {
        background:
            'repeating-linear-gradient(0deg, rgb(240 194 75 / 0.25) 0 6px, transparent 6px 30px), repeating-linear-gradient(90deg, rgb(240 194 75 / 0.25) 0 6px, transparent 6px 30px), #1d2c4a',
        ribbon: '#f7f2e8',
    },
    {
        background: 'conic-gradient(#b8892b 25%, #a07524 0 50%, #b8892b 0 75%, #a07524 0) 0 0 / 24px 24px',
        ribbon: '#9e2b25',
    },
    {
        background: 'repeating-linear-gradient(-45deg, transparent 0 10px, rgb(247 242 232 / 0.18) 10px 12px), #5a2340',
        ribbon: '#f0c24b',
    },
    {
        background: 'radial-gradient(circle, #e0483e 3px, transparent 3.5px) 0 0 / 22px 22px, #f7f2e8',
        ribbon: '#1f5a3e',
    },
];

const TAG_TILT = ['-rotate-3', 'rotate-2', '-rotate-1', 'rotate-3', 'rotate-1', '-rotate-2'];

function Door({ day }: { day: DaySummary }) {
    const [first, second] = stars(day);
    const wrapped = first && second;
    const paper = PAPERS[(day.day * 5) % PAPERS.length];

    return (
        <Link
            href={`/days/${day.day}`}
            className={`group relative flex h-full flex-col justify-between overflow-hidden rounded-xl border p-4 shadow-lg transition hover:-translate-y-1 ${
                wrapped
                    ? 'border-black/20 hover:shadow-[0_0_28px_rgb(240_194_75/0.3)]'
                    : 'border-dashed border-pine-700 bg-pine-900 hover:border-frost/40'
            }`}
            style={wrapped ? { background: paper.background } : undefined}
        >
            {wrapped && <Ribbon color={paper.ribbon} />}
            <span className="relative w-fit rounded-full bg-pine-950/85 px-3 py-0.5 font-serif text-3xl text-snow">
                {day.day}
            </span>
            <span
                className={`relative w-fit max-w-full rounded-sm bg-snow px-2.5 py-1 text-pine-950 shadow ${TAG_TILT[day.day % TAG_TILT.length]}`}
            >
                <span className="block text-sm leading-snug font-medium">{day.title}</span>
                <span className="block font-mono text-xs text-holly" aria-label="stars">
                    {first ? '★' : '☆'}
                    {second ? '★' : '☆'}
                </span>
            </span>
        </Link>
    );
}

function Ribbon({ color }: { color: string }) {
    return (
        <span aria-hidden>
            <span className="absolute inset-y-0 right-8 w-3" style={{ background: color }} />
            <span className="absolute inset-x-0 top-10 h-3" style={{ background: color }} />
            <span
                className="absolute top-7 right-6 size-7 rotate-45 rounded-sm border-4"
                style={{ borderColor: color }}
            />
        </span>
    );
}
