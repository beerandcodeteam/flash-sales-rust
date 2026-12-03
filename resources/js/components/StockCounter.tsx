import { stockPercentage, stockState, type StockState } from '@/lib/stock';

interface Props {
    remaining: number;
    total: number;
    sold: number;
}

const numberColor: Record<StockState, string> = {
    normal: 'text-foreground',
    critical: 'text-alert',
    'sold-out': 'text-foreground-muted',
};

const barColor: Record<StockState, string> = {
    normal: 'bg-accent',
    critical: 'bg-alert-bar',
    'sold-out': 'bg-transparent',
};

export default function StockCounter({ remaining, total, sold }: Props) {
    const pct = stockPercentage(remaining, total);
    const state = stockState(remaining, pct);

    return (
        <div className="flex flex-col gap-4 rounded-[20px] border border-border bg-surface p-7">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="text-[15px] font-semibold">Ingressos restantes</span>
                <span className="inline-flex items-center gap-2 text-[13px] text-foreground-secondary">
                    <span className="size-2 animate-pulse rounded-full bg-success" aria-hidden="true" />
                    ao vivo · atualiza a cada 1s
                </span>
            </div>
            <div className="flex items-baseline gap-2.5">
                <span className={`font-mono text-counter font-bold ${numberColor[state]}`}>{remaining}</span>
                <span className="font-mono text-2xl text-foreground-secondary">/ {total}</span>
            </div>
            <div
                className="h-2.5 overflow-hidden rounded-full bg-border"
                role="progressbar"
                aria-label="Estoque restante"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={pct}
            >
                <div
                    className={`h-full rounded-full transition-[width] duration-400 ease-[ease] ${barColor[state]}`}
                    style={{ width: `${state === 'sold-out' ? 0 : pct}%` }}
                />
            </div>
            <div className="flex justify-between gap-3 text-sm text-foreground-secondary">
                <span>{sold} vendidos</span>
                <span>{pct}% do estoque</span>
            </div>
        </div>
    );
}
