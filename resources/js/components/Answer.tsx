interface Props {
    label: string;
    value: string | null;
    earned: boolean;
    note?: string;
    hidden?: boolean;
}

export default function Answer({ label, value, earned, note, hidden = false }: Props) {
    return (
        <div className={`rounded-lg border bg-pine-900/80 px-4 py-3 ${earned ? 'border-gold/50' : 'border-pine-700'}`}>
            <div className="flex items-center justify-between text-xs tracking-wide text-frost uppercase">
                {label}
                <span className={earned ? 'text-gold' : 'text-pine-700'}>★</span>
            </div>
            <div className="mt-1 font-mono text-lg break-all">
                {value === null ? (
                    <span className="text-frost/60">{note ?? 'not saved'}</span>
                ) : hidden ? (
                    <>
                        <span className="blur-sm select-none" aria-hidden>
                            {value}
                        </span>
                        <span className="sr-only">spoiler hidden</span>
                    </>
                ) : (
                    value
                )}
            </div>
        </div>
    );
}
