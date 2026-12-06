import { Head, Link, router, useForm } from '@inertiajs/react';
import { BookOpen, Copy, FileEdit, Lock, LockOpen, Plus, Search, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { Pagination } from '@/components/Pagination';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator } from '@/types';

interface SubjectOption {
    id: string;
    code: string;
    name: string;
}

interface DirectoryOption {
    id: string;
    name: string;
    slug: string;
}

interface BankWeights {
    pilihan_ganda: number;
    pilihan_ganda_komplek: number;
    menjodohkan: number;
    isian_singkat: number;
    listening: number;
    esay: number;
    mengurutkan: number;
    benar_salah: number;
    setuju_tidak: number;
}

interface QuestionBankRow {
    id: string;
    code: string;
    subject_id: string;
    subject_code: string;
    subject_name: string;
    author_id: string;
    author_name: string;
    directory_id: string;
    directory_name: string;
    quota_pg: number;
    option_count_pg: number;
    quota_listening: number;
    option_count_listening: number;
    quota_essay: number;
    quota_pg_complex: number;
    quota_short_answer: number;
    quota_matching: number;
    quota_ordering: number;
    quota_true_false: number;
    quota_agree_disagree: number;
    total_quota: number;
    actual_count: number;
    weights: BankWeights;
    is_locked: boolean;
    lock_key: string | null;
}

interface QuestionBankIndexProps {
    banks: Paginator<QuestionBankRow>;
    subjects: SubjectOption[];
    directories: DirectoryOption[];
    filters: { search: string; subject_id: string };
}

const DEFAULT_WEIGHTS: BankWeights = {
    pilihan_ganda: 100,
    pilihan_ganda_komplek: 0,
    menjodohkan: 0,
    isian_singkat: 0,
    listening: 0,
    esay: 0,
    mengurutkan: 0,
    benar_salah: 0,
    setuju_tidak: 0,
};

type QuotaKey =
    | 'quota_pg'
    | 'quota_listening'
    | 'quota_essay'
    | 'quota_pg_complex'
    | 'quota_short_answer'
    | 'quota_matching'
    | 'quota_ordering'
    | 'quota_true_false'
    | 'quota_agree_disagree';

type WeightKey = keyof BankWeights;

const MATRIX_ROWS: { label: string; quotaKey: QuotaKey; weightKey: WeightKey }[] = [
    { label: '1. Pilihan Ganda (PG)', quotaKey: 'quota_pg', weightKey: 'pilihan_ganda' },
    { label: '2. Esai / Uraian', quotaKey: 'quota_essay', weightKey: 'esay' },
    { label: '3. Listening Audio', quotaKey: 'quota_listening', weightKey: 'listening' },
    { label: '4. PG Kompleks', quotaKey: 'quota_pg_complex', weightKey: 'pilihan_ganda_komplek' },
    { label: '5. Menjodohkan', quotaKey: 'quota_matching', weightKey: 'menjodohkan' },
    { label: '6. Isian Singkat', quotaKey: 'quota_short_answer', weightKey: 'isian_singkat' },
    { label: '7. Mengurutkan', quotaKey: 'quota_ordering', weightKey: 'mengurutkan' },
    { label: '8. Benar / Salah', quotaKey: 'quota_true_false', weightKey: 'benar_salah' },
    { label: '9. Setuju / Tidak + Argumen', quotaKey: 'quota_agree_disagree', weightKey: 'setuju_tidak' },
];

export default function QuestionBankIndex({ banks, subjects, directories, filters }: QuestionBankIndexProps) {
    const [search, setSearch] = useState(filters.search);
    const [subjectFilter, setSubjectFilter] = useState(filters.subject_id);
    const [modalOpen, setModalOpen] = useState(false);
    const [editing, setEditing] = useState<QuestionBankRow | null>(null);
    const [deleteTarget, setDeleteTarget] = useState<QuestionBankRow | null>(null);
    const [processingAction, setProcessingAction] = useState(false);

    const form = useForm<{
        code: string;
        subject_id: string;
        directory_id: string;
        quota_pg: number;
        option_count_pg: number;
        quota_listening: number;
        option_count_listening: number;
        quota_essay: number;
        quota_pg_complex: number;
        quota_short_answer: number;
        quota_matching: number;
        quota_ordering: number;
        quota_true_false: number;
        quota_agree_disagree: number;
        weights: BankWeights;
    }>({
        code: '',
        subject_id: subjects[0]?.id ?? '',
        directory_id: '',
        quota_pg: 40,
        option_count_pg: 4,
        quota_listening: 0,
        option_count_listening: 4,
        quota_essay: 0,
        quota_pg_complex: 0,
        quota_short_answer: 0,
        quota_matching: 0,
        quota_ordering: 0,
        quota_true_false: 0,
        quota_agree_disagree: 0,
        weights: { ...DEFAULT_WEIGHTS },
    });

    const totalWeight = Object.values(form.data.weights).reduce((acc, v) => acc + (Number(v) || 0), 0);
    const totalQuota = MATRIX_ROWS.reduce((acc, row) => acc + (Number(form.data[row.quotaKey]) || 0), 0);

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get('/question-banks', { search, subject_id: subjectFilter }, { preserveState: true, replace: true });
    }

    function openCreate() {
        setEditing(null);
        form.setData({
            code: '',
            subject_id: subjects[0]?.id ?? '',
            directory_id: '',
            quota_pg: 40,
            option_count_pg: 4,
            quota_listening: 0,
            option_count_listening: 4,
            quota_essay: 0,
            quota_pg_complex: 0,
            quota_short_answer: 0,
            quota_matching: 0,
            quota_ordering: 0,
            quota_true_false: 0,
            quota_agree_disagree: 0,
            weights: { ...DEFAULT_WEIGHTS },
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(bank: QuestionBankRow) {
        setEditing(bank);
        form.setData({
            code: bank.code,
            subject_id: bank.subject_id,
            directory_id: bank.directory_id,
            quota_pg: bank.quota_pg,
            option_count_pg: bank.option_count_pg,
            quota_listening: bank.quota_listening,
            option_count_listening: bank.option_count_listening,
            quota_essay: bank.quota_essay,
            quota_pg_complex: bank.quota_pg_complex,
            quota_short_answer: bank.quota_short_answer,
            quota_matching: bank.quota_matching,
            quota_ordering: bank.quota_ordering,
            quota_true_false: bank.quota_true_false,
            quota_agree_disagree: bank.quota_agree_disagree,
            weights: { ...bank.weights },
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function distributeWeightsEvenly() {
        const activeRows = MATRIX_ROWS.filter((r) => form.data[r.quotaKey] > 0);
        if (activeRows.length === 0) return;

        const next: BankWeights = {
            pilihan_ganda: 0,
            pilihan_ganda_komplek: 0,
            menjodohkan: 0,
            isian_singkat: 0,
            listening: 0,
            esay: 0,
            mengurutkan: 0,
            benar_salah: 0,
            setuju_tidak: 0,
        };
        const base = Math.floor(100 / activeRows.length);
        const rem = 100 - base * activeRows.length;
        activeRows.forEach((row, idx) => {
            next[row.weightKey] = base + (idx === 0 ? rem : 0);
        });
        form.setData('weights', next);
    }

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            directory_id: data.directory_id || null,
        }));

        if (editing) {
            form.put(`/question-banks/${editing.id}`, {
                onSuccess: () => setModalOpen(false),
            });
        } else {
            form.post('/question-banks', {
                onSuccess: () => setModalOpen(false),
            });
        }
    }

    function handleToggleLock(bank: QuestionBankRow) {
        router.post(`/question-banks/${bank.id}/toggle-lock`, {}, { preserveScroll: true });
    }

    function handleDuplicate(bank: QuestionBankRow) {
        router.post(`/question-banks/${bank.id}/duplicate`, {}, { preserveScroll: true });
    }

    function handleDelete() {
        if (!deleteTarget) return;
        setProcessingAction(true);
        router.delete(`/question-banks/${deleteTarget.id}`, {
            onFinish: () => {
                setProcessingAction(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout title="Bank Soal">
            <Head title="Bank Soal" />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <form onSubmit={applyFilter} className="flex flex-1 flex-wrap items-center gap-2.5">
                    <div className="relative min-w-[200px] flex-1 max-w-xs">
                        <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]" />
                        <input
                            type="text"
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            placeholder="Cari kode bank soal..."
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white pr-3 pl-9 text-sm text-[#182019] focus:border-[#54A042] focus:outline-none"
                        />
                    </div>
                    <select
                        value={subjectFilter}
                        onChange={(e) => setSubjectFilter(e.target.value)}
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-3 text-sm text-[#182019] focus:border-[#54A042] focus:outline-none"
                    >
                        <option value="">Semua Mata Pelajaran</option>
                        {subjects.map((s) => (
                            <option key={s.id} value={s.id}>
                                {s.code} — {s.name}
                            </option>
                        ))}
                    </select>
                    <button
                        type="submit"
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3.5 text-xs font-semibold text-[#182019] transition hover:bg-[#DCE2DA]"
                    >
                        Filter
                    </button>
                </form>

                <button
                    type="button"
                    onClick={openCreate}
                    className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                >
                    <Plus className="h-4 w-4" strokeWidth={1.75} />
                    Buat Bank Soal
                </button>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED]/70 text-xs font-semibold uppercase tracking-wide text-[#526055]">
                            <tr>
                                <th className="px-4 py-3">Kode Bank</th>
                                <th className="px-4 py-3">Mata Pelajaran</th>
                                <th className="px-4 py-3">Penyusun</th>
                                <th className="px-4 py-3">Butir Soal</th>
                                <th className="px-4 py-3">Status</th>
                                <th className="px-4 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#DCE2DA]">
                            {banks.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-sm text-[#526055]">
                                        Belum ada bank soal yang cocok. Klik &ldquo;Buat Bank Soal&rdquo; untuk memulai.
                                    </td>
                                </tr>
                            ) : (
                                banks.data.map((bank) => (
                                    <tr key={bank.id} className="hover:bg-[#F7F8F6]/70">
                                        <td className="px-4 py-3 font-mono text-xs font-semibold text-[#182019]">
                                            <Link
                                                href={`/question-banks/${bank.id}/questions`}
                                                className="text-[#2E6B20] hover:underline"
                                            >
                                                {bank.code}
                                            </Link>
                                        </td>
                                        <td className="px-4 py-3">
                                            <p className="font-medium text-[#182019]">{bank.subject_name}</p>
                                            <p className="font-mono text-xs text-[#526055]">{bank.subject_code}</p>
                                        </td>
                                        <td className="px-4 py-3 text-xs text-[#526055]">{bank.author_name}</td>
                                        <td className="px-4 py-3">
                                            <div className="flex items-center gap-2">
                                                <span className="font-mono text-xs font-semibold text-[#182019]">
                                                    {bank.actual_count} / {bank.total_quota}
                                                </span>
                                                <StatusBadge
                                                    tone={
                                                        bank.total_quota > 0 && bank.actual_count >= bank.total_quota
                                                            ? 'emerald'
                                                            : 'neutral'
                                                    }
                                                >
                                                    {bank.actual_count} soal
                                                </StatusBadge>
                                            </div>
                                        </td>
                                        <td className="px-4 py-3">
                                            <StatusBadge tone={bank.is_locked ? 'amber' : 'emerald'}>
                                                {bank.is_locked ? 'Terkunci' : 'Terbuka'}
                                            </StatusBadge>
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="flex items-center justify-end gap-1.5">
                                                <Link
                                                    href={`/question-banks/${bank.id}/questions`}
                                                    className="inline-flex h-8 items-center gap-1 rounded-lg bg-[#EAF4E7] px-2.5 text-xs font-semibold text-[#2E6B20] transition hover:bg-[#D7EAD2]"
                                                >
                                                    <BookOpen className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    Editor Soal
                                                </Link>
                                                <button
                                                    type="button"
                                                    onClick={() => handleToggleLock(bank)}
                                                    title={bank.is_locked ? 'Buka Kunci Bank' : 'Kunci Bank'}
                                                    className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] transition hover:bg-[#EEF2ED] hover:text-[#182019]"
                                                >
                                                    {bank.is_locked ? (
                                                        <LockOpen className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    ) : (
                                                        <Lock className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    )}
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => handleDuplicate(bank)}
                                                    title="Duplikat Bank Soal"
                                                    className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] transition hover:bg-[#EEF2ED] hover:text-[#182019]"
                                                >
                                                    <Copy className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                </button>
                                                {!bank.is_locked && (
                                                    <>
                                                        <button
                                                            type="button"
                                                            onClick={() => openEdit(bank)}
                                                            title="Edit Konfigurasi"
                                                            className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] transition hover:bg-[#EEF2ED] hover:text-[#182019]"
                                                        >
                                                            <FileEdit className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => setDeleteTarget(bank)}
                                                            title="Hapus Bank Soal"
                                                            className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#F8CACA] text-[#C82828] transition hover:bg-[#FDECEC]"
                                                        >
                                                            <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                        </button>
                                                    </>
                                                )}
                                            </div>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>

                <Pagination paginator={banks} />
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={editing ? `Edit Bank Soal: ${editing.code}` : 'Buat Bank Soal Baru'}
                subtitle="Atur kuota dan bobot nilai (%) per tipe soal. Total bobot aktif harus tepat 100%."
                maxWidthClass="max-w-3xl"
            >
                <form onSubmit={handleSubmit} className="space-y-4">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">Kode Bank Soal</label>
                            <input
                                type="text"
                                value={form.data.code}
                                onChange={(e) => form.setData('code', e.target.value.toUpperCase())}
                                placeholder="PAS-ARB-XII-2026"
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm uppercase focus:border-[#54A042] focus:outline-none"
                                required
                            />
                            {form.errors.code && <p className="mt-1 text-xs text-[#C82828]">{form.errors.code}</p>}
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">Mata Pelajaran</label>
                            <select
                                value={form.data.subject_id}
                                onChange={(e) => form.setData('subject_id', e.target.value)}
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                required
                            >
                                <option value="">Pilih Mata Pelajaran</option>
                                {subjects.map((s) => (
                                    <option key={s.id} value={s.id}>
                                        {s.code} — {s.name}
                                    </option>
                                ))}
                            </select>
                            {form.errors.subject_id && (
                                <p className="mt-1 text-xs text-[#C82828]">{form.errors.subject_id}</p>
                            )}
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">
                                Direktori Media (Opsional)
                            </label>
                            <select
                                value={form.data.directory_id}
                                onChange={(e) => form.setData('directory_id', e.target.value)}
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-3 text-sm focus:border-[#54A042] focus:outline-none"
                            >
                                <option value="">Otomatis buat direktori baru</option>
                                {directories.map((d) => (
                                    <option key={d.id} value={d.id}>
                                        {d.name} (/media/{d.slug})
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div className="grid grid-cols-2 gap-2">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-[#182019]">Opsi PG</label>
                                <select
                                    value={form.data.option_count_pg}
                                    onChange={(e) => form.setData('option_count_pg', Number(e.target.value))}
                                    className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                >
                                    {[2, 3, 4, 5].map((n) => (
                                        <option key={n} value={n}>
                                            {n} Opsi
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-[#182019]">
                                    Opsi Listening
                                </label>
                                <select
                                    value={form.data.option_count_listening}
                                    onChange={(e) => form.setData('option_count_listening', Number(e.target.value))}
                                    className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                >
                                    {[2, 3, 4, 5].map((n) => (
                                        <option key={n} value={n}>
                                            {n} Opsi
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>
                    </div>

                    <div className="overflow-hidden rounded-lg border border-[#DCE2DA]">
                        <div className="flex items-center justify-between border-b border-[#DCE2DA] bg-[#EEF2ED]/70 px-3 py-2">
                            <span className="text-xs font-semibold text-[#182019]">Matriks Kuota &amp; Bobot (%)</span>
                            <button
                                type="button"
                                onClick={distributeWeightsEvenly}
                                className="rounded border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold text-[#2E6B20] transition hover:bg-[#EAF4E7]"
                            >
                                Bagi Rata 100%
                            </button>
                        </div>
                        <table className="w-full text-xs">
                            <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] text-[#526055]">
                                <tr>
                                    <th className="px-3 py-2 text-left">Tipe Soal</th>
                                    <th className="w-28 px-3 py-2 text-right">Kuota Soal</th>
                                    <th className="w-28 px-3 py-2 text-right">Bobot (%)</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {MATRIX_ROWS.map((row) => (
                                    <tr key={row.quotaKey}>
                                        <td className="px-3 py-1.5 font-medium text-[#182019]">{row.label}</td>
                                        <td className="px-3 py-1.5">
                                            <input
                                                type="number"
                                                min={0}
                                                max={500}
                                                value={form.data[row.quotaKey]}
                                                onChange={(e) =>
                                                    form.setData(row.quotaKey, Math.max(0, Number(e.target.value) || 0))
                                                }
                                                className="h-8 w-full rounded border border-[#DCE2DA] px-2 text-right font-mono focus:border-[#54A042] focus:outline-none"
                                            />
                                        </td>
                                        <td className="px-3 py-1.5">
                                            <input
                                                type="number"
                                                min={0}
                                                max={100}
                                                value={form.data.weights[row.weightKey]}
                                                onChange={(e) =>
                                                    form.setData('weights', {
                                                        ...form.data.weights,
                                                        [row.weightKey]: Math.max(
                                                            0,
                                                            Math.min(100, Number(e.target.value) || 0),
                                                        ),
                                                    })
                                                }
                                                className="h-8 w-full rounded border border-[#DCE2DA] px-2 text-right font-mono focus:border-[#54A042] focus:outline-none"
                                            />
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                            <tfoot className="border-t border-[#DCE2DA] bg-[#F7F8F6] font-semibold">
                                <tr>
                                    <td className="px-3 py-2 text-[#182019]">Total</td>
                                    <td className="px-3 py-2 text-right font-mono">{totalQuota} soal</td>
                                    <td
                                        className={`px-3 py-2 text-right font-mono ${totalQuota === 0 || totalWeight === 100 ? 'text-[#2E6B20]' : 'text-[#C82828]'}`}
                                    >
                                        {totalWeight}%
                                    </td>
                                </tr>
                            </tfoot>
                        </table>
                    </div>

                    {form.errors.weights && <p className="text-xs font-medium text-[#C82828]">{form.errors.weights}</p>}

                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-3">
                        <button
                            type="button"
                            onClick={() => setModalOpen(false)}
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-4 text-xs font-semibold text-[#182019] transition hover:bg-[#EEF2ED]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white transition hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            {form.processing ? 'Menyimpan...' : editing ? 'Simpan Perubahan' : 'Buat Bank Soal'}
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={deleteTarget !== null}
                onClose={() => setDeleteTarget(null)}
                onConfirm={handleDelete}
                processing={processingAction}
                title="Hapus Bank Soal"
                message={`Bank soal ${deleteTarget?.code ?? ''} beserta seluruh butir soal di dalamnya akan dihapus. Lanjutkan?`}
            />
        </StaffLayout>
    );
}
