export type BadgeTone = 'emerald' | 'crimson' | 'amber' | 'blue' | 'neutral';

interface StatusBadgeProps {
    tone?: BadgeTone;
    children: React.ReactNode;
}

const TONE_CLASSES: Record<BadgeTone, string> = {
    emerald: 'bg-[#EAF4E7] text-[#2E6B20] border-[#CFE3C9]',
    crimson: 'bg-[#FDECEC] text-[#961B1B] border-[#F8CACA]',
    amber: 'bg-[#FEF3C7] text-[#92400E] border-[#FDE68A]',
    blue: 'bg-[#EFF6FF] text-[#1D4ED8] border-[#BFDBFE]',
    neutral: 'bg-[#EEF2ED] text-[#526055] border-[#DCE2DA]',
};

export function StatusBadge({ tone = 'neutral', children }: StatusBadgeProps) {
    return (
        <span
            className={`inline-flex items-center gap-1.5 rounded-md border px-2 py-0.5 text-xs font-semibold ${TONE_CLASSES[tone]}`}
        >
            {children}
        </span>
    );
}
