const brl = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' });

export function formatBRL(cents: number): string {
    return brl.format(cents / 100);
}

export function ticketsLabel(quantity: number): string {
    return quantity === 1 ? '1 ingresso' : `${quantity} ingressos`;
}
