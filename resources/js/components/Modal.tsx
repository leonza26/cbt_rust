import { X } from 'lucide-react';
import { useEffect, type ReactNode } from 'react';

interface ModalProps {
    open: boolean;
    onClose: () => void;
    title: string;
    subtitle?: string;
    maxWidthClass?: string;
    children: ReactNode;
}

export function Modal({ open, onClose, title, subtitle, maxWidthClass = 'max-w-lg', children }: ModalProps) {
    useEffect(() => {
        if (!open) return;
        function handleKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') onClose();
        }
        window.addEventListener('keydown', handleKeyDown);
        return () => window.removeEventListener('keydown', handleKeyDown);
    }, [open, onClose]);

    if (!open) {
        return null;
    }

    return (
        <div role="dialog" aria-modal="true" className="fixed inset-0 z-50 flex items-center justify-center p-4">
            <div className="fixed inset-0 bg-[#182019]/45" onClick={onClose} />
            <div
                className={`relative z-10 flex max-h-[90dvh] w-full flex-col overflow-hidden rounded-xl border border-[#DCE2DA] bg-white shadow-lg ${maxWidthClass}`}
            >
                <div className="flex items-start justify-between gap-4 border-b border-[#DCE2DA] px-5 py-4">
                    <div className="min-w-0">
                        <h3 className="text-base font-semibold text-[#182019]">{title}</h3>
                        {subtitle && <p className="mt-0.5 text-xs text-[#526055]">{subtitle}</p>}
                    </div>
                    <button
                        type="button"
                        onClick={onClose}
                        aria-label="Tutup dialog"
                        className="rounded-lg p-1 text-[#526055] transition hover:bg-[#EEF2ED] hover:text-[#182019]"
                    >
                        <X className="h-4 w-4" strokeWidth={1.75} />
                    </button>
                </div>
                <div className="overflow-y-auto px-5 py-4">{children}</div>
            </div>
        </div>
    );
}
