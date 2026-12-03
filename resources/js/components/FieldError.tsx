import StatusBadge from '@/components/StatusBadge';

interface Props {
    id?: string;
    message: string;
}

export default function FieldError({ id, message }: Props) {
    return (
        <span id={id} className="flex items-center gap-2 text-[13px] text-alert">
            <StatusBadge status={422} className="border-alert-border font-bold" />
            {message}
        </span>
    );
}
