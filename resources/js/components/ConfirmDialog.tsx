import { AlertTriangle } from 'lucide-react';

import { Modal } from '@/components/Modal';

interface ConfirmDialogProps {
    open: boolean;
    onClose: () => void;
    onConfirm: () => void;
    title: string;
    message: string;
    confirmLabel?: string;
    processing?: boolean;
}

export function ConfirmDialog({
    open,
    onClose,
    onConfirm,
    title,
    message,
    confirmLabel = 'Hapus',
    processing = false,
}: ConfirmDialogProps) {
    return (
        <Modal open={open} onClose={onClose} title={title} maxWidthClass="max-w-md">
            <div className="flex items-start gap-3">
                <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-[#F8CACA] bg-[#FDECEC] text-[#C82828]">
                    <AlertTriangle className="h-4 w-4" strokeWidth={1.75} />
                </div>
                <p className="text-sm leading-relaxed text-[#526055]">{message}</p>
            </div>

            <div className="mt-5 flex justify-end gap-2.5 border-t border-[#DCE2DA] pt-4">
                <button
                    type="button"
                    onClick={onClose}
                    disabled={processing}
                    className="min-h-[38px] rounded-lg border border-[#DCE2DA] bg-white px-4 py-1.5 text-xs font-semibold text-[#182019] transition hover:bg-[#EEF2ED]"
                >
                    Batal
                </button>
                <button
                    type="button"
                    onClick={onConfirm}
                    disabled={processing}
                    className="min-h-[38px] rounded-lg bg-[#C82828] px-4 py-1.5 text-xs font-semibold text-white transition hover:bg-[#A91F1F] disabled:opacity-60"
                >
                    {processing ? 'Memproses...' : confirmLabel}
                </button>
            </div>
        </Modal>
    );
}
