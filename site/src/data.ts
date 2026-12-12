import exported from '../../export/days.json';

export interface Day {
    day: number;
    title: string;
    lessonHtml: string | null;
    partsSolved: number;
    partOne: string | null;
    partTwo: string | null;
    inputStats: { lines: number; characters: number } | null;
}

export const SITE_NAME = 'AoC 2026 Explorations';
export const YEAR: number = exported.year;
export const days: Day[] = exported.days;

/** A day with no second puzzle awards its second star along with the first, like the final day. */
export function stars({ partOne, partTwo, partsSolved }: Day): [boolean, boolean] {
    const first = partOne !== null;
    return [first, partsSolved === 1 ? first : partTwo !== null];
}

export function url(path: string): string {
    return `${import.meta.env.BASE_URL.replace(/\/$/, '')}${path}`;
}
