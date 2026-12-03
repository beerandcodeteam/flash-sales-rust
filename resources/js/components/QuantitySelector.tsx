import FieldError from '@/components/FieldError';

export const QUANTITIES = [1, 2, 3, 4] as const;

export type Quantity = (typeof QUANTITIES)[number];

export const DEFAULT_QUANTITY: Quantity = 1;

interface Props {
    value: Quantity;
    onChange: (value: Quantity) => void;
    error?: string;
}

export default function QuantitySelector({ value, onChange, error }: Props) {
    return (
        <fieldset className="m-0 min-w-0 border-0 p-0">
            <legend className="mb-2 p-0 text-sm font-medium">Quantidade</legend>
            <div className="grid grid-cols-4 gap-2">
                {QUANTITIES.map((quantity) => {
                    const selected = quantity === value;

                    return (
                        <button
                            key={quantity}
                            type="button"
                            aria-pressed={selected}
                            onClick={() => onChange(quantity)}
                            className={`h-12 cursor-pointer rounded-xl border font-mono text-base font-bold ${
                                selected
                                    ? 'border-accent bg-accent text-on-accent'
                                    : 'border-border bg-transparent text-foreground hover:border-border-strong'
                            }`}
                        >
                            {quantity}
                        </button>
                    );
                })}
            </div>
            <span className="mt-2 block text-[13px] text-foreground-secondary">Até 4 ingressos por e-mail.</span>
            {error && (
                <div className="mt-2">
                    <FieldError message={error} />
                </div>
            )}
        </fieldset>
    );
}
