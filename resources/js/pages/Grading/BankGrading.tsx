import { Head, Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft, CheckCircle2, FileSpreadsheet, Save, Search, Upload } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { RichQuestionRenderer } from '@/components/RichQuestionRenderer';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface GradingAnswerItem {
    answer_id: string;
    student_exam_id: string;
    student_id: string;
    exam_number: string;
    student_name: string;
    schedule_alias: string;
    question_id: string;
    question_type: number;
    question_type_label: string;
    is_rtl: boolean;
    prompt_html: string;
    reference_html: string | null;
    student_answer_display: string;
    chosen_option_label: string | null;
    argument_text: string | null;
    current_point: number | null;
    is_graded: boolean;
}

interface BankGradingProps {
    bank: {
        id: string;
        code: string;
        subject_name: string;
        essay_weight: number;
        argument_weight: number;
    };
    items: GradingAnswerItem[];
    templateDownloadUrl: string;
    stats: {
        total: number;
        graded: number;
        pending: number;
    };
    filters: {
        kind: string;
        status: string;
        q: string;
    };
}

function GradingAnswerCard({ item }: { item: GradingAnswerItem }) {
    const [scoreInput, setScoreInput] = useState<string>(item.current_point !== null ? String(item.current_point) : '');
    const [saving, setSaving] = useState(false);

    function handleSave(e: FormEvent) {
        e.preventDefault();
        const parsed = Number(scoreInput);
        if (!Number.isFinite(parsed) || parsed < 0 || parsed > 100) {
            return;
        }
        setSaving(true);
        router.post(
            `/grading/answers/${item.answer_id}`,
            { point: parsed },
            {
                preserveScroll: true,
                onFinish: () => setSaving(false),
            },
        );
    }

    return (
        <div className="rounded-xl border border-[#DCE2DA] bg-white p-5">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#DCE2DA] pb-3">
                <div className="flex flex-wrap items-center gap-2">
                    <span className="font-mono text-xs font-bold text-[#2E6B20]">{item.exam_number}</span>
                    <span className="text-sm font-semibold text-[#182019]">{item.student_name}</span>
                    <span className="rounded bg-[#EEF2ED] px-2 py-0.5 text-xs text-[#526055]">
                        {item.schedule_alias}
                    </span>
                    <StatusBadge tone="blue">{item.question_type_label}</StatusBadge>
                </div>
                {item.is_graded ? (
                    <StatusBadge tone="emerald">
                        <CheckCircle2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                        Nilai: <span className="font-mono tabular-nums">{item.current_point}</span>
                    </StatusBadge>
                ) : (
                    <StatusBadge tone="amber">Belum Dinilai</StatusBadge>
                )}
            </div>

            <div className="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-2">
                <div className="rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] p-3.5">
                    <div className="mb-1.5 text-[11px] font-semibold uppercase tracking-wide text-[#526055]">
                        Pertanyaan
                    </div>
                    <RichQuestionRenderer html={item.prompt_html} isRtl={item.is_rtl} className="text-sm" />
                    {item.reference_html && (
                        <div className="mt-3 border-t border-[#DCE2DA] pt-2.5">
                            <div className="mb-1 text-[11px] font-semibold uppercase tracking-wide text-[#526055]">
                                Rubrik / Rujukan
                            </div>
                            <RichQuestionRenderer
                                html={item.reference_html}
                                isRtl={item.is_rtl}
                                className="text-xs text-[#526055]"
                            />
                        </div>
                    )}
                </div>

                <div className="flex flex-col justify-between rounded-lg border border-[#DCE2DA] bg-white p-3.5">
                    <div>
                        <div className="mb-1.5 text-[11px] font-semibold uppercase tracking-wide text-[#526055]">
                            Jawaban Peserta
                        </div>
                        {item.chosen_option_label && (
                            <div className="mb-2">
                                <StatusBadge tone="neutral">Pilihan: {item.chosen_option_label}</StatusBadge>
                            </div>
                        )}
                        <p className="whitespace-pre-wrap text-sm leading-relaxed text-[#182019]">
                            {item.argument_text || item.student_answer_display || (
                                <span className="italic text-[#526055]">Peserta tidak mengisi jawaban.</span>
                            )}
                        </p>
                    </div>

                    <form
                        onSubmit={handleSave}
                        className="mt-4 flex flex-wrap items-end gap-2.5 border-t border-[#DCE2DA] pt-3"
                    >
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#526055]">
                                Poin Koreksi (0 – 100)
                            </label>
                            <input
                                type="number"
                                step="0.01"
                                min="0"
                                max="100"
                                value={scoreInput}
                                onChange={(e) => setScoreInput(e.target.value)}
                                placeholder="0.00"
                                required
                                className="h-9 w-36 rounded-lg border border-[#DCE2DA] bg-white px-3 font-mono text-sm tabular-nums text-[#182019] focus:border-[#54A042] focus:outline-none"
                            />
                        </div>
                        <button
                            type="submit"
                            disabled={saving}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            <Save className="h-3.5 w-3.5" strokeWidth={1.75} />
                            {saving ? 'Menyimpan...' : 'Simpan Nilai'}
                        </button>
                    </form>
                </div>
            </div>
        </div>
    );
}

export default function BankGrading({ bank, items, templateDownloadUrl, stats, filters }: BankGradingProps) {
    const [searchText, setSearchText] = useState(filters.q);
    const [kind, setKind] = useState(filters.kind);
    const [status, setStatus] = useState(filters.status);

    const importForm = useForm<{ file: File | null }>({ file: null });

    function applyFilters(nextKind = kind, nextStatus = status, nextQ = searchText) {
        router.get(
            `/grading/banks/${bank.id}`,
            { kind: nextKind, status: nextStatus, q: nextQ },
            { preserveState: true, replace: true },
        );
    }

    function handleSearchSubmit(e: FormEvent) {
        e.preventDefault();
        applyFilters(kind, status, searchText);
    }

    function handleExcelImport(e: FormEvent) {
        e.preventDefault();
        if (!importForm.data.file) return;
        importForm.post(`/grading/banks/${bank.id}/import-excel`, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => importForm.reset('file'),
        });
    }

    return (
        <StaffLayout
            title={`Koreksi ${bank.code}`}
            actions={
                <Link
                    href="/grading"
                    className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                >
                    <ArrowLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                    Daftar Bank
                </Link>
            }
        >
            <Head title={`Koreksi ${bank.code} — DiniyahCBT`} />

            <div className="mb-5 flex flex-col gap-4 rounded-xl border border-[#DCE2DA] bg-white p-5 lg:flex-row lg:items-center lg:justify-between">
                <div>
                    <div className="font-mono text-xs font-bold text-[#2E6B20]">{bank.code}</div>
                    <h2 className="text-base font-bold text-[#182019]">{bank.subject_name}</h2>
                    <p className="mt-0.5 text-xs text-[#526055]">
                        Bobot Esai: {bank.essay_weight}% • Bobot Setuju/Tidak + Argumen: {bank.argument_weight}% • Total{' '}
                        {stats.total} jawaban ({stats.graded} selesai, {stats.pending} menunggu)
                    </p>
                </div>

                <div className="flex flex-wrap items-center gap-2.5">
                    <a
                        href={templateDownloadUrl}
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                    >
                        <FileSpreadsheet className="h-4 w-4 text-[#54A042]" strokeWidth={1.75} />
                        Unduh Template Excel (5m)
                    </a>

                    <form onSubmit={handleExcelImport} className="flex flex-wrap items-center gap-2">
                        <input
                            type="file"
                            accept=".xlsx,.xls"
                            onChange={(e) => importForm.setData('file', e.target.files?.[0] ?? null)}
                            className="block w-52 text-xs text-[#526055] file:mr-2 file:rounded-lg file:border file:border-[#DCE2DA] file:bg-[#F7F8F6] file:px-2.5 file:py-1.5 file:text-xs file:font-semibold file:text-[#182019]"
                        />
                        <button
                            type="submit"
                            disabled={!importForm.data.file || importForm.processing}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-50"
                        >
                            <Upload className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Import Nilai Excel
                        </button>
                    </form>
                </div>
            </div>

            {importForm.errors.file && (
                <div className="mb-4 rounded-lg border border-[#F8CACA] bg-[#FDECEC] px-4 py-2.5 text-xs text-[#961B1B]">
                    {importForm.errors.file}
                </div>
            )}

            <form
                onSubmit={handleSearchSubmit}
                className="mb-4 flex flex-wrap items-center gap-2.5 rounded-xl border border-[#DCE2DA] bg-white p-3.5"
            >
                <div className="relative min-w-[220px] flex-1">
                    <Search
                        className="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-[#526055]"
                        strokeWidth={1.75}
                    />
                    <input
                        type="text"
                        value={searchText}
                        onChange={(e) => setSearchText(e.target.value)}
                        placeholder="Cari nama atau nomor ujian peserta..."
                        className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white pl-9 pr-3 text-xs text-[#182019] focus:border-[#54A042] focus:outline-none"
                    />
                </div>
                <select
                    value={kind}
                    onChange={(e) => {
                        setKind(e.target.value);
                        applyFilters(e.target.value, status, searchText);
                    }}
                    className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs text-[#182019]"
                >
                    <option value="all">Semua Tipe Subjektif</option>
                    <option value="essay">Esai / Uraian Saja</option>
                    <option value="argument">Setuju / Tidak + Argumen Saja</option>
                </select>
                <select
                    value={status}
                    onChange={(e) => {
                        setStatus(e.target.value);
                        applyFilters(kind, e.target.value, searchText);
                    }}
                    className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs text-[#182019]"
                >
                    <option value="all">Semua Status</option>
                    <option value="pending">Belum Dinilai</option>
                    <option value="graded">Sudah Dinilai</option>
                </select>
                <button
                    type="submit"
                    className="h-9 rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] px-4 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                >
                    Filter
                </button>
            </form>

            {items.length === 0 ? (
                <div className="rounded-xl border border-[#DCE2DA] bg-white px-5 py-12 text-center text-sm text-[#526055]">
                    Tidak ada jawaban subjektif yang cocok dengan filter ini.
                </div>
            ) : (
                <div className="space-y-4">
                    {items.map((item) => (
                        <GradingAnswerCard key={`${item.answer_id}-${item.current_point ?? 'none'}`} item={item} />
                    ))}
                </div>
            )}
        </StaffLayout>
    );
}
