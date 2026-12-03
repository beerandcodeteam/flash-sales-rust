import { type FormEvent, useCallback, useEffect, useRef, useState } from 'react';
import BuyButton from '@/components/BuyButton';
import EmailField from '@/components/EmailField';
import FeedbackMessage, { type Feedback } from '@/components/FeedbackMessage';
import QuantitySelector, { DEFAULT_QUANTITY, type Quantity } from '@/components/QuantitySelector';
import StockCounter from '@/components/StockCounter';
import CheckoutLayout from '@/layouts/CheckoutLayout';
import type { CheckoutRequest, ConflictError, OrderPayload, StatsPayload, ValidationError } from '@/lib/api';
import { formatBRL } from '@/lib/format';

interface CheckoutEvent {
    id: number;
    name: string;
    price_cents: number;
}

interface Props {
    event: CheckoutEvent;
}

const POLL_INTERVAL_MS = 1000;

type FieldErrors = ValidationError['errors'];

type CheckoutOutcome = { feedback: Feedback | null; errors: FieldErrors };

async function placeOrder(order: CheckoutRequest): Promise<CheckoutOutcome> {
    let response: Response;
    try {
        response = await fetch('/api/checkout', {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
            body: JSON.stringify(order),
        });
    } catch {
        return { feedback: { kind: 'error' }, errors: {} };
    }

    const body: unknown = await response.json().catch(() => null);

    if (response.status === 201 && body) {
        const placed = body as OrderPayload;

        return {
            feedback: { kind: 'success', orderId: placed.id, quantity: placed.quantity, email: placed.email },
            errors: {},
        };
    }

    if (response.status === 409 && body) {
        const conflict = body as ConflictError;
        const feedback: Feedback =
            conflict.error === 'conflict' ? { kind: 'conflict', message: conflict.message } : { kind: conflict.error };

        return { feedback, errors: {} };
    }

    if (response.status === 422 && body) {
        const { errors } = body as ValidationError;
        if (errors?.email || errors?.quantity) {
            return { feedback: null, errors };
        }
    }

    return { feedback: { kind: 'error', status: response.status }, errors: {} };
}

// A failed poll keeps the last stats on screen; the next cycle simply tries again.
function useEventStats(eventId: number) {
    const [stats, setStats] = useState<StatsPayload | null>(null);
    const refreshRef = useRef<() => void>(() => {});

    useEffect(() => {
        let active = true;
        let timer: ReturnType<typeof setTimeout> | undefined;
        let inFlight = false;

        const poll = async () => {
            if (inFlight) {
                return;
            }
            inFlight = true;
            clearTimeout(timer);

            try {
                const response = await fetch(`/api/events/${eventId}/stats`, {
                    headers: { Accept: 'application/json' },
                });
                if (active && response.ok) {
                    setStats((await response.json()) as StatsPayload);
                }
            } catch {
                // Network failure: keep the last known stats.
            } finally {
                inFlight = false;
                if (active) {
                    timer = setTimeout(poll, POLL_INTERVAL_MS);
                }
            }
        };

        refreshRef.current = () => void poll();
        void poll();

        return () => {
            active = false;
            clearTimeout(timer);
        };
    }, [eventId]);

    const refresh = useCallback(() => refreshRef.current(), []);

    return { stats, refresh };
}

export default function Checkout({ event }: Props) {
    const [email, setEmail] = useState('');
    const [quantity, setQuantity] = useState<Quantity>(DEFAULT_QUANTITY);
    const [sending, setSending] = useState(false);
    const [feedback, setFeedback] = useState<Feedback | null>(null);
    const [errors, setErrors] = useState<FieldErrors>({});
    const sendingRef = useRef(false);
    const { stats, refresh } = useEventStats(event.id);
    const soldOut = stats !== null && stats.remaining_tickets <= 0;
    const price = formatBRL(event.price_cents);

    const changeEmail = (value: string) => {
        setEmail(value);
        setErrors((current) => ({ ...current, email: undefined }));
    };

    const changeQuantity = (value: Quantity) => {
        setQuantity(value);
        setErrors((current) => ({ ...current, quantity: undefined }));
    };

    const submit = async (submitEvent: FormEvent<HTMLFormElement>) => {
        submitEvent.preventDefault();
        if (sendingRef.current || soldOut) {
            return;
        }

        sendingRef.current = true;
        setSending(true);
        setFeedback(null);
        setErrors({});

        const outcome = await placeOrder({ event_id: event.id, email, quantity });

        sendingRef.current = false;
        setSending(false);
        setFeedback(outcome.feedback);
        setErrors(outcome.errors);
        if (outcome.feedback?.kind === 'success') {
            refresh();
        }
    };

    return (
        <CheckoutLayout
            aside={
                <>
                    <div className="flex flex-col gap-1.5">
                        <h2 className="m-0 font-display text-2xl font-bold">Garanta seu ingresso</h2>
                        <div className="flex justify-between text-[15px] text-foreground-secondary">
                            <span>Preço unitário</span>
                            <span className="font-mono text-foreground">{price}</span>
                        </div>
                    </div>
                    <form noValidate onSubmit={submit} className="m-0 flex flex-col gap-5">
                        <EmailField value={email} onChange={changeEmail} error={errors.email?.[0]} />
                        <QuantitySelector value={quantity} onChange={changeQuantity} error={errors.quantity?.[0]} />
                        <div className="flex items-baseline justify-between border-t border-border pt-4">
                            <span className="text-[15px] text-foreground-secondary">Total</span>
                            <span className="font-mono text-lg font-bold">
                                {quantity} × {price}
                            </span>
                        </div>
                        <BuyButton state={sending ? 'sending' : soldOut ? 'sold-out' : 'idle'} />
                    </form>
                    {feedback && <FeedbackMessage feedback={feedback} />}
                    <span className="text-center text-xs text-foreground-tertiary">
                        Pagamento simulado · um pedido por e-mail
                    </span>
                </>
            }
        >
            <span className="inline-flex items-center gap-2 self-start text-[13px] font-semibold tracking-[0.08em] text-accent uppercase">
                <span
                    className="size-2 animate-[pulse_1.2s_ease-in-out_infinite] rounded-full bg-accent"
                    aria-hidden="true"
                />
                Venda relâmpago
            </span>
            <h1 className="m-0 font-display text-display font-bold">{event.name}</h1>
            <StockCounter
                remaining={stats?.remaining_tickets ?? 0}
                total={stats?.total_tickets ?? 0}
                sold={stats?.sold_tickets ?? 0}
            />
        </CheckoutLayout>
    );
}
