import type { ReactNode } from 'react';

interface Props {
    children: ReactNode;
    aside: ReactNode;
}

export default function CheckoutLayout({ children, aside }: Props) {
    return (
        <div className="min-h-screen bg-background font-sans text-foreground">
            <header className="mx-auto flex max-w-[1184px] flex-wrap items-center justify-between gap-4 px-8 py-6">
                <div className="flex items-center gap-2.5">
                    <span className="flex size-9 items-center justify-center rounded-[10px] bg-accent text-on-accent">
                        <svg
                            width="20"
                            height="20"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="2.2"
                            strokeLinecap="round"
                            strokeLinejoin="round"
                            aria-hidden="true"
                        >
                            <path d="M13 2 4 14h7l-1 8 9-12h-7l1-8z" />
                        </svg>
                    </span>
                    <span className="font-display text-[19px] font-bold tracking-[-0.01em]">Flash Sale</span>
                </div>
                <div className="flex items-center gap-2 text-[13px] text-foreground-secondary">
                    <span>Rodando em</span>
                    <span className="rounded-full border border-border bg-elevated px-3 py-1.5 font-mono text-[13px] font-bold text-foreground">
                        Rust
                    </span>
                </div>
            </header>
            <main className="mx-auto flex max-w-[1184px] flex-wrap items-start gap-8 px-8 pt-4 pb-16">
                <section className="flex min-w-0 flex-[999_1_520px] flex-col gap-4">{children}</section>
                <aside className="flex min-w-0 flex-[1_1_380px] flex-col gap-5 rounded-[20px] border border-border bg-surface p-7">
                    {aside}
                </aside>
            </main>
        </div>
    );
}
