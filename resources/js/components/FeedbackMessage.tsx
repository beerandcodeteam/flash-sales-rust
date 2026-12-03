import type { ReactNode } from 'react';
import StatusBadge from '@/components/StatusBadge';
import { ticketsLabel } from '@/lib/format';

export type Feedback =
    | { kind: 'success'; orderId: number; quantity: number; email: string }
    | { kind: 'sold_out' }
    | { kind: 'already_purchased' }
    | { kind: 'conflict'; message: string }
    | { kind: 'error'; status?: number };

interface Props {
    feedback: Feedback;
}

const tones = {
    success: {
        box: 'border-success-border bg-success-surface',
        title: 'text-success',
        badge: 'border-success-border',
        icon: 'text-success',
    },
    neutral: {
        box: 'border-border-strong bg-elevated',
        title: 'text-foreground',
        badge: 'border-border-strong text-foreground-secondary',
        icon: 'text-accent',
    },
    alert: {
        box: 'border-alert-border bg-alert-surface',
        title: 'text-alert',
        badge: 'border-alert-border',
        icon: 'text-alert',
    },
};

function Icon({ className, children }: { className: string; children: ReactNode }) {
    return (
        <svg
            className={`flex-none ${className}`}
            width="22"
            height="22"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
        >
            {children}
        </svg>
    );
}

const checkIcon = (
    <>
        <circle cx="12" cy="12" r="9" />
        <path d="m8 12 3 3 5-6" />
    </>
);

const forbiddenIcon = (
    <>
        <circle cx="12" cy="12" r="9" />
        <path d="M5.6 5.6l12.8 12.8" />
    </>
);

const userBlockedIcon = (
    <>
        <circle cx="9" cy="8" r="4" />
        <path d="M2 21a7 7 0 0 1 14 0M17 8l5 5M22 8l-5 5" />
    </>
);

function content(feedback: Feedback) {
    switch (feedback.kind) {
        case 'success':
            return {
                role: 'status',
                tone: tones.success,
                icon: checkIcon,
                title: 'Compra confirmada',
                status: 201,
                text: `Pedido #${feedback.orderId} · ${ticketsLabel(feedback.quantity)} para ${feedback.email}`,
            };
        case 'sold_out':
            return {
                role: 'alert',
                tone: tones.neutral,
                icon: forbiddenIcon,
                title: 'Ingressos esgotados',
                status: 409,
                text: 'Não há estoque suficiente para essa quantidade.',
            };
        case 'already_purchased':
            return {
                role: 'alert',
                tone: tones.alert,
                icon: userBlockedIcon,
                title: 'Este e-mail já comprou',
                status: 409,
                text: 'Cada e-mail pode comprar uma única vez por evento.',
            };
        case 'conflict':
            return {
                role: 'alert',
                tone: tones.neutral,
                icon: forbiddenIcon,
                title: 'Tente novamente',
                status: 409,
                text: feedback.message,
            };
        case 'error':
            return {
                role: 'alert',
                tone: tones.neutral,
                icon: forbiddenIcon,
                title: 'Não foi possível concluir a compra',
                status: feedback.status,
                text: 'Algo deu errado. Tente novamente em instantes.',
            };
    }
}

export default function FeedbackMessage({ feedback }: Props) {
    const { role, tone, icon, title, status, text } = content(feedback);

    return (
        <div role={role} className={`flex gap-3 rounded-[14px] border p-4 ${tone.box}`}>
            <Icon className={tone.icon}>{icon}</Icon>
            <div className="flex min-w-0 flex-col gap-1">
                <span className={`flex items-center gap-2 font-semibold ${tone.title}`}>
                    {title}
                    {status !== undefined && <StatusBadge status={status} className={tone.badge} />}
                </span>
                <span className="text-sm [overflow-wrap:anywhere] text-foreground-soft">{text}</span>
            </div>
        </div>
    );
}
