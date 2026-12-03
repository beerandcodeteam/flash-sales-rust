export interface EventPayload {
    id: number;
    name: string;
    price_cents: number;
    remaining_tickets: number;
}

export interface StatsPayload {
    event_id: number;
    total_tickets: number;
    sold_tickets: number;
    orders_count: number;
    remaining_tickets: number;
}

export interface CheckoutRequest {
    event_id: number;
    email: string;
    quantity: number;
}

export interface OrderPayload {
    id: number;
    event_id: number;
    email: string;
    quantity: number;
    total_cents: number;
    created_at: string;
}

export interface ConflictError {
    message: string;
    error: 'sold_out' | 'already_purchased' | 'conflict';
}

export interface ValidationError {
    message: string;
    errors: Partial<Record<keyof CheckoutRequest, string[]>>;
}
