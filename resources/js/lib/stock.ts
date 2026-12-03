export type StockState = 'normal' | 'critical' | 'sold-out';

export function stockPercentage(remaining: number, total: number): number {
    return total > 0 ? Math.round((remaining / total) * 100) : 0;
}

export function stockState(remaining: number, pct: number): StockState {
    if (remaining <= 0) {
        return 'sold-out';
    }

    return pct <= 20 ? 'critical' : 'normal';
}
