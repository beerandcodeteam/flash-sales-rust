interface Props {
    status: number;
    className?: string;
}

export default function StatusBadge({ status, className = '' }: Props) {
    return <span className={`rounded-md border px-1.5 py-0.5 font-mono text-[11px] ${className}`}>{status}</span>;
}
