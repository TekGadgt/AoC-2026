interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <div className="flex min-h-screen items-center justify-center px-6">
                <main className="flex items-center gap-4 text-frost">
                    <span className="border-r border-pine-700 pr-4 font-serif text-3xl text-holly">{error.status}</span>
                    <p className="text-sm">{error.message}</p>
                </main>
            </div>
        </>
    );
}
