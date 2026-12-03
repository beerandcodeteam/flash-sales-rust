import FieldError from '@/components/FieldError';

interface Props {
    value: string;
    onChange: (value: string) => void;
    error?: string;
    id?: string;
    name?: string;
}

export default function EmailField({ value, onChange, error, id = 'email', name = 'email' }: Props) {
    const errorId = `${id}-error`;

    return (
        <div className="flex flex-col gap-2">
            <label htmlFor={id} className="text-sm font-medium">
                E-mail
            </label>
            <input
                id={id}
                name={name}
                type="email"
                autoComplete="email"
                placeholder="voce@email.com"
                value={value}
                onChange={(event) => onChange(event.target.value)}
                aria-invalid={error ? 'true' : 'false'}
                aria-describedby={error ? errorId : undefined}
                className={`h-[52px] rounded-xl border bg-background px-4 font-sans text-base text-foreground ${
                    error ? 'border-alert-bar' : 'border-border focus:border-accent focus:ring-3 focus:ring-accent/20'
                }`}
            />
            {error && <FieldError id={errorId} message={error} />}
        </div>
    );
}
