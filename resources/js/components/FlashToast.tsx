import { CheckCircle2, X } from 'lucide-react';
import { useEffect, useState } from 'react';

interface FlashToastProps {
    message: string | null | undefined;
}

export function FlashToast({ message }: FlashToastProps) {
    const [visible, setVisible] = useState(Boolean(message));

    useEffect(() => {
        setVisible(Boolean(message));
    }, [message]);

    if (!message || !visible) {
        return null;
    }

    return (
        <div
            role="status"
            className="mb-5 flex items-center justify-between gap-3 rounded-lg border border-[#CFE3C9] bg-[#EAF4E7] px-4 py-3 text-sm font-medium text-[#2E6B20]"
        >
            <div className="flex items-center gap-2.5">
                <CheckCircle2 className="h-4 w-4 shrink-0" strokeWidth={1.75} />
                <span>{message}</span>
            </div>
            <button
                type="button"
                onClick={() => setVisible(false)}
                aria-label="Tutup notifikasi"
                className="rounded p-1 text-[#2E6B20] transition hover:bg-white/60"
            >
                <X className="h-4 w-4" strokeWidth={1.75} />
            </button>
        </div>
    );
}
