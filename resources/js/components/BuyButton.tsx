export type BuyButtonState = 'idle' | 'sending' | 'sold-out';

interface Props {
    state: BuyButtonState;
}

const base = 'flex h-14 w-full items-center justify-center rounded-[14px] font-display text-lg font-bold';

export default function BuyButton({ state }: Props) {
    if (state === 'sending') {
        return (
            <button
                type="button"
                disabled
                aria-busy="true"
                className={`${base} cursor-progress gap-2.5 border-0 bg-accent text-on-accent opacity-75`}
            >
                <svg
                    className="animate-spin"
                    width="20"
                    height="20"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2.5"
                    strokeLinecap="round"
                    aria-hidden="true"
                >
                    <path d="M21 12a9 9 0 1 1-9-9" />
                </svg>
                Processando compra…
            </button>
        );
    }

    if (state === 'sold-out') {
        return (
            <button
                type="button"
                disabled
                className={`${base} cursor-not-allowed border border-border bg-elevated text-foreground-secondary`}
            >
                Esgotado
            </button>
        );
    }

    return (
        <button
            type="submit"
            className={`${base} cursor-pointer border-0 bg-accent text-on-accent hover:bg-accent-hover`}
        >
            Comprar
        </button>
    );
}
