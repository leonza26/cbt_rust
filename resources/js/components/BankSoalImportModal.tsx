import { router } from '@inertiajs/react';
import { AlertCircle, CheckCircle2, ClipboardPaste, FileSpreadsheet, FileText, Trash2 } from 'lucide-react';
import { useState } from 'react';

import { Modal } from '@/components/Modal';
import { RichQuestionRenderer } from '@/components/RichQuestionRenderer';
import { StatusBadge } from '@/components/StatusBadge';

export interface ImportedOptionDraft {
    option_html: string;
    is_correct: boolean;
    meta_json: Record<string, unknown> | null;
}

export interface ImportedQuestionDraft {
    question_type: number;
    layout: number;
    is_rtl: boolean;
    case_sensitive: boolean;
    prompt_html: string;
    reference_html: string | null;
    options: ImportedOptionDraft[];
    warnings: string[];
}

interface ImportPreviewResponse {
    items: ImportedQuestionDraft[];
    extracted_media_count: number;
    errors: string[];
}

interface BankSoalImportModalProps {
    open: boolean;
    onClose: () => void;
    bankId: string;
    bankCode: string;
    questionTypeLabels: Record<number, string>;
}

type ImportMode = 'docx' | 'excel' | 'paste';

function readXsrfToken(): string {
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    if (match?.[1]) {
        return decodeURIComponent(match[1]);
    }
    const meta = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]');
    return meta?.content ?? '';
}

export function BankSoalImportModal({ open, onClose, bankId, bankCode, questionTypeLabels }: BankSoalImportModalProps) {
    const [mode, setMode] = useState<ImportMode>('docx');
    const [file, setFile] = useState<File | null>(null);
    const [rawText, setRawText] = useState('');
    const [loadingPreview, setLoadingPreview] = useState(false);
    const [committing, setCommitting] = useState(false);
    const [errorMessage, setErrorMessage] = useState<string | null>(null);
    const [preview, setPreview] = useState<ImportPreviewResponse | null>(null);
    const [selectedItems, setSelectedItems] = useState<boolean[]>([]);

    function resetAll() {
        setPreview(null);
        setSelectedItems([]);
        setErrorMessage(null);
        setFile(null);
    }

    async function handlePreview() {
        setLoadingPreview(true);
        setErrorMessage(null);

        try {
            const formData = new FormData();
            formData.append('mode', mode);
            if (mode === 'paste') {
                formData.append('raw_text', rawText);
            } else if (file) {
                formData.append('file', file);
            }

            const response = await fetch(`/question-banks/${bankId}/import-preview`, {
                method: 'POST',
                headers: {
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': readXsrfToken(),
                },
                body: formData,
            });

            if (!response.ok) {
                const body = (await response.json().catch(() => null)) as {
                    message?: string;
                    errors?: Record<string, string[] | string>;
                } | null;
                const firstErr = body?.errors ? Object.values(body.errors).flat()[0] : undefined;
                throw new Error(firstErr ?? body?.message ?? `Gagal memproses pratinjau (${response.status}).`);
            }

            const data = (await response.json()) as ImportPreviewResponse;
            setPreview(data);
            setSelectedItems(data.items.map(() => true));
        } catch (err) {
            setErrorMessage(err instanceof Error ? err.message : 'Terjadi kesalahan saat membaca berkas impor.');
        } finally {
            setLoadingPreview(false);
        }
    }

    function updateDraftType(index: number, nextType: number) {
        if (!preview) return;
        const next = [...preview.items];
        const current = next[index];
        if (!current) return;
        next[index] = { ...current, question_type: nextType };
        setPreview({ ...preview, items: next });
    }

    function toggleDraftRtl(index: number) {
        if (!preview) return;
        const next = [...preview.items];
        const current = next[index];
        if (!current) return;
        next[index] = { ...current, is_rtl: !current.is_rtl };
        setPreview({ ...preview, items: next });
    }

    function removeDraft(index: number) {
        if (!preview) return;
        setPreview({
            ...preview,
            items: preview.items.filter((_, idx) => idx !== index),
        });
        setSelectedItems((prev) => prev.filter((_, idx) => idx !== index));
    }

    function handleCommit() {
        if (!preview) return;
        const approved = preview.items.filter((_, idx) => selectedItems[idx]);
        if (approved.length === 0) {
            setErrorMessage('Pilih minimal 1 soal untuk disimpan ke bank soal.');
            return;
        }

        setCommitting(true);
        router.post(`/question-banks/${bankId}/import-commit`, { items: approved } as never, {
            preserveScroll: true,
            onSuccess: () => {
                resetAll();
                onClose();
            },
            onError: (errors) => {
                const first = Object.values(errors)[0];
                setErrorMessage(typeof first === 'string' ? first : 'Gagal menyimpan hasil impor.');
            },
            onFinish: () => setCommitting(false),
        });
    }

    const activeCount = selectedItems.filter(Boolean).length;

    return (
        <Modal
            open={open}
            onClose={onClose}
            title={`Import Soal ke ${bankCode}`}
            subtitle="Semua hasil impor ditampilkan sebagai pratinjau terlebih dahulu sebelum ditulis ke basis data."
            maxWidthClass="max-w-4xl"
        >
            <div className="space-y-4">
                <div className="flex flex-wrap gap-2 border-b border-[#DCE2DA] pb-3">
                    <button
                        type="button"
                        onClick={() => {
                            setMode('docx');
                            resetAll();
                        }}
                        className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-semibold transition ${
                            mode === 'docx'
                                ? 'border-[#54A042] bg-[#EAF4E7] text-[#2E6B20]'
                                : 'border-[#DCE2DA] bg-white text-[#526055] hover:bg-[#EEF2ED]'
                        }`}
                    >
                        <FileText className="h-3.5 w-3.5" strokeWidth={1.75} />
                        Word (.docx) + Gambar
                    </button>
                    <button
                        type="button"
                        onClick={() => {
                            setMode('excel');
                            resetAll();
                        }}
                        className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-semibold transition ${
                            mode === 'excel'
                                ? 'border-[#54A042] bg-[#EAF4E7] text-[#2E6B20]'
                                : 'border-[#DCE2DA] bg-white text-[#526055] hover:bg-[#EEF2ED]'
                        }`}
                    >
                        <FileSpreadsheet className="h-3.5 w-3.5" strokeWidth={1.75} />
                        Excel (.xlsx / .xls)
                    </button>
                    <button
                        type="button"
                        onClick={() => {
                            setMode('paste');
                            resetAll();
                        }}
                        className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-semibold transition ${
                            mode === 'paste'
                                ? 'border-[#54A042] bg-[#EAF4E7] text-[#2E6B20]'
                                : 'border-[#DCE2DA] bg-white text-[#526055] hover:bg-[#EEF2ED]'
                        }`}
                    >
                        <ClipboardPaste className="h-3.5 w-3.5" strokeWidth={1.75} />
                        Paste Naskah Teks
                    </button>
                </div>

                {!preview ? (
                    <div className="space-y-3">
                        {mode === 'docx' && (
                            <div className="space-y-2 rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] p-4">
                                <p className="text-xs leading-relaxed text-[#526055]">
                                    Format standar Word: <span className="font-mono font-semibold">S:1)</span> diikuti
                                    opsi <span className="font-mono font-semibold">A:) B:) C:) D:)</span> dan baris{' '}
                                    <span className="font-mono font-semibold">JAWAB: B</span>. Gambar tertanam otomatis
                                    dikonversi menjadi WebP.
                                </p>
                                <input
                                    type="file"
                                    accept=".docx"
                                    onChange={(e) => setFile(e.target.files?.[0] ?? null)}
                                    className="block w-full text-xs text-[#182019] file:mr-3 file:rounded-lg file:border-0 file:bg-[#54A042] file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-white"
                                />
                            </div>
                        )}

                        {mode === 'excel' && (
                            <div className="space-y-2 rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] p-4">
                                <p className="text-xs leading-relaxed text-[#526055]">
                                    Kolom sheet pertama (baris 1 header dilewati):{' '}
                                    <span className="font-mono">
                                        [Pertanyaan, Tipe (1-9), Kunci Jawaban, Opsi A, Opsi B, Opsi C, Opsi D, Opsi E]
                                    </span>
                                    .
                                </p>
                                <input
                                    type="file"
                                    accept=".xlsx,.xls"
                                    onChange={(e) => setFile(e.target.files?.[0] ?? null)}
                                    className="block w-full text-xs text-[#182019] file:mr-3 file:rounded-lg file:border-0 file:bg-[#54A042] file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-white"
                                />
                            </div>
                        )}

                        {mode === 'paste' && (
                            <div className="space-y-2">
                                <p className="text-xs text-[#526055]">
                                    Tempel naskah soal (format <span className="font-mono">S:1)</span> +{' '}
                                    <span className="font-mono">A:)</span> + <span className="font-mono">JAWAB: A</span>{' '}
                                    atau penanda <span className="font-mono">1.</span> +{' '}
                                    <span className="font-mono">A.</span>):
                                </p>
                                <textarea
                                    rows={8}
                                    value={rawText}
                                    onChange={(e) => setRawText(e.target.value)}
                                    placeholder={'S:1) Berapakah hasil $2^3$?\nA:) 6\nB:) 8\nC:) 9\nJAWAB: B'}
                                    className="w-full rounded-lg border border-[#DCE2DA] p-3 font-mono text-xs focus:border-[#54A042] focus:outline-none"
                                />
                            </div>
                        )}

                        {errorMessage && (
                            <div className="rounded-lg border border-[#F8CACA] bg-[#FDECEC] px-3 py-2 text-xs text-[#961B1B]">
                                {errorMessage}
                            </div>
                        )}

                        <div className="flex justify-end gap-2 pt-2">
                            <button
                                type="button"
                                onClick={onClose}
                                className="h-9 rounded-lg border border-[#DCE2DA] px-4 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                            >
                                Tutup
                            </button>
                            <button
                                type="button"
                                onClick={() => void handlePreview()}
                                disabled={loadingPreview || (mode === 'paste' ? !rawText.trim() : !file)}
                                className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white transition hover:bg-[#3F7F30] disabled:opacity-60"
                            >
                                {loadingPreview ? 'Memproses...' : 'Proses & Pratinjau'}
                            </button>
                        </div>
                    </div>
                ) : (
                    <div className="space-y-3">
                        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-[#CFE3C9] bg-[#EAF4E7] px-3.5 py-2.5 text-xs text-[#2E6B20]">
                            <div className="flex items-center gap-2 font-semibold">
                                <CheckCircle2 className="h-4 w-4" strokeWidth={1.75} />
                                {preview.items.length} soal terbaca ({activeCount} terpilih)
                                {preview.extracted_media_count > 0 &&
                                    ` • ${preview.extracted_media_count} gambar dikonversi ke WebP`}
                            </div>
                            <button
                                type="button"
                                onClick={resetAll}
                                className="rounded border border-[#CFE3C9] bg-white px-2.5 py-1 text-xs font-semibold text-[#2E6B20] hover:bg-[#F7F8F6]"
                            >
                                Ganti Sumber
                            </button>
                        </div>

                        {preview.errors.length > 0 && (
                            <div className="space-y-1 rounded-lg border border-[#FDE68A] bg-[#FEF3C7] p-3 text-xs text-[#92400E]">
                                {preview.errors.map((err, idx) => (
                                    <p key={idx} className="flex items-start gap-1.5">
                                        <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" strokeWidth={1.75} />
                                        {err}
                                    </p>
                                ))}
                            </div>
                        )}

                        {errorMessage && (
                            <div className="rounded-lg border border-[#F8CACA] bg-[#FDECEC] px-3 py-2 text-xs text-[#961B1B]">
                                {errorMessage}
                            </div>
                        )}

                        <div className="max-h-[45dvh] space-y-3 overflow-y-auto pr-1">
                            {preview.items.map((item, idx) => (
                                <div
                                    key={idx}
                                    className={`rounded-lg border p-3.5 ${
                                        selectedItems[idx]
                                            ? 'border-[#DCE2DA] bg-white'
                                            : 'border-[#DCE2DA] bg-[#F7F8F6] opacity-60'
                                    }`}
                                >
                                    <div className="mb-2 flex flex-wrap items-center justify-between gap-2 border-b border-[#DCE2DA] pb-2">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <input
                                                type="checkbox"
                                                checked={Boolean(selectedItems[idx])}
                                                onChange={(e) =>
                                                    setSelectedItems((prev) =>
                                                        prev.map((v, i) => (i === idx ? e.target.checked : v)),
                                                    )
                                                }
                                                className="h-4 w-4 accent-[#54A042]"
                                            />
                                            <span className="font-mono text-xs font-bold text-[#182019]">
                                                #{idx + 1}
                                            </span>
                                            <select
                                                value={item.question_type}
                                                onChange={(e) => updateDraftType(idx, Number(e.target.value))}
                                                className="h-7 rounded border border-[#DCE2DA] bg-white px-2 text-xs"
                                            >
                                                {Object.entries(questionTypeLabels).map(([val, label]) => (
                                                    <option key={val} value={val}>
                                                        {label}
                                                    </option>
                                                ))}
                                            </select>
                                            <button
                                                type="button"
                                                onClick={() => toggleDraftRtl(idx)}
                                                className={`rounded border px-2 py-0.5 text-[11px] font-semibold ${
                                                    item.is_rtl
                                                        ? 'border-[#CFE3C9] bg-[#EAF4E7] text-[#2E6B20]'
                                                        : 'border-[#DCE2DA] bg-white text-[#526055]'
                                                }`}
                                            >
                                                {item.is_rtl ? 'RTL Aktif' : 'LTR'}
                                            </button>
                                        </div>

                                        <button
                                            type="button"
                                            onClick={() => removeDraft(idx)}
                                            className="rounded p-1 text-[#C82828] hover:bg-[#FDECEC]"
                                            title="Buang dari pratinjau"
                                        >
                                            <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                        </button>
                                    </div>

                                    <RichQuestionRenderer
                                        html={item.prompt_html}
                                        isRtl={item.is_rtl}
                                        className="text-sm"
                                    />

                                    {item.options.length > 0 && (
                                        <div className="mt-2.5 grid grid-cols-1 gap-1.5 sm:grid-cols-2">
                                            {item.options.map((opt, optIdx) => (
                                                <div
                                                    key={optIdx}
                                                    className={`flex items-start gap-2 rounded-md border px-2.5 py-1.5 text-xs ${
                                                        opt.is_correct
                                                            ? 'border-[#54A042] bg-[#EAF4E7]'
                                                            : 'border-[#DCE2DA] bg-[#F7F8F6]'
                                                    }`}
                                                >
                                                    <span className="font-mono font-bold text-[#182019]">
                                                        {String.fromCharCode(65 + optIdx)}.
                                                    </span>
                                                    <div className="min-w-0 flex-1">
                                                        <RichQuestionRenderer
                                                            html={opt.option_html}
                                                            isRtl={item.is_rtl}
                                                        />
                                                    </div>
                                                    {opt.is_correct && <StatusBadge tone="emerald">Kunci</StatusBadge>}
                                                </div>
                                            ))}
                                        </div>
                                    )}

                                    {item.warnings.length > 0 && (
                                        <div className="mt-2 space-y-0.5 text-[11px] text-[#92400E]">
                                            {item.warnings.map((w, wIdx) => (
                                                <p key={wIdx}>• {w}</p>
                                            ))}
                                        </div>
                                    )}
                                </div>
                            ))}
                        </div>

                        <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-3">
                            <button
                                type="button"
                                onClick={onClose}
                                className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-4 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                            >
                                Batal
                            </button>
                            <button
                                type="button"
                                onClick={handleCommit}
                                disabled={committing || activeCount === 0}
                                className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white transition hover:bg-[#3F7F30] disabled:opacity-60"
                            >
                                {committing ? 'Menyimpan...' : `Simpan ${activeCount} Soal ke Bank`}
                            </button>
                        </div>
                    </div>
                )}
            </div>
        </Modal>
    );
}
