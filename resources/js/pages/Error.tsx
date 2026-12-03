interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-background px-6 text-foreground">
            <main className="flex items-center gap-4 text-foreground-secondary">
                <span className="border-r border-border pr-4 font-mono text-lg font-bold text-foreground">
                    {error.status}
                </span>
                <p className="text-sm">{error.message}</p>
            </main>
        </div>
    );
}
