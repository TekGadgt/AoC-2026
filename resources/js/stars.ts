export interface Parts {
    partOne: string | null;
    partTwo: string | null;
    partsSolved: number;
}

/** A day with no second puzzle awards its second star along with the first, like the final day. */
export function stars({ partOne, partTwo, partsSolved }: Parts): [boolean, boolean] {
    const first = partOne !== null;
    return [first, partsSolved === 1 ? first : partTwo !== null];
}
