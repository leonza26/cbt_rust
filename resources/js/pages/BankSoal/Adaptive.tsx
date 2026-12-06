import { Head, router, useForm } from '@inertiajs/react';
import { FileEdit, Plus, Search, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { Pagination } from '@/components/Pagination';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator } from '@/types';

interface SubjectOption {
    id: string;
    code: string;
    name: string;
}

interface AdaptiveBankRow {
    id: string;
    subject_id: string;
    subject_code: string;
    subject_name: string;
    code: string;
    name: string;
    max_pg: number;
}

interface AdaptiveProps {
    banks: Paginator<AdaptiveBankRow>;
    subjects: SubjectOption[];
    filters: { search: string; subject_id: string };
}

export default function AdaptiveBanks({ banks, subjects, filters }: AdaptiveProps) {
    const [search, setSearch] = useState(filters.search);
    const [subjectFilter, setSubjectFilter] = useState(filters.subject_id);
    const [modalOpen, setModalOpen] = useState(false);
    const [editing, setEditing] = useState<AdaptiveBankRow | null>(null);
    const [deleteTarget, setDeleteTarget] = useState<AdaptiveBankRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const form = useForm({
        code: '',
        name: '',
        subject_id: subjects[0]?.id ?? '',
        max_pg: 40,
    });

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get('/adaptive-banks', { search, subject_id: subjectFilter }, { preserveState: true, replace: true });
    }

    function openCreate() {
        setEditing(null);
        form.setData({
            code: '',
            name: '',
            subject_id: subjects[0]?.id ?? '',
            max_pg: 40,
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(row: AdaptiveBankRow) {
        setEditing(row);
        form.setData({
            code: row.code,
            name: row.name,
            subject_id: row.subject_id,
            max_pg: row.max_pg,
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        if (editing) {
            form.put(`/adaptive-banks/${editing.id}`, { onSuccess: () => setModalOpen(false) });
        } else {
            form.post('/adaptive-banks', { onSuccess: () => setModalOpen(false) });
        }
    }

    function handleDelete() {
        if (!deleteTarget) return;
        setDeleting(true);
        router.delete(`/adaptive-banks/${deleteTarget.id}`, {
            onFinish: () => {
                setDeleting(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout title="Bank Soal Adaptif">
            <Head title="Bank Soal Adaptif" />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <form onSubmit={applyFilter} className="flex flex-1 flex-wrap items-center gap-2.5">
                    <div className="relative min-w-[200px] flex-1 max-w-xs">
                        <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]" />
                        <input
                            type="text"
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            placeholder="Cari kode / nama bank adaptif..."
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
                    Tambah Bank Adaptif
                </button>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED]/70 text-xs font-semibold uppercase tracking-wide text-[#526055]">
                        <tr>
                            <th className="px-4 py-3">Kode</th>
                            <th className="px-4 py-3">Nama Bank Adaptif</th>
                            <th className="px-4 py-3">Mata Pelajaran</th>
                            <th className="px-4 py-3 text-right">Batas Maks PG</th>
                            <th className="px-4 py-3 text-right">Aksi</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[#DCE2DA]">
                        {banks.data.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-sm text-[#526055]">
                                    Belum ada data bank soal adaptif.
                                </td>
                            </tr>
                        ) : (
                            banks.data.map((row) => (
                                <tr key={row.id} className="hover:bg-[#F7F8F6]/70">
                                    <td className="px-4 py-3 font-mono text-xs font-semibold text-[#182019]">
                                        {row.code}
                                    </td>
                                    <td className="px-4 py-3 font-medium text-[#182019]">{row.name}</td>
                                    <td className="px-4 py-3 text-xs text-[#526055]">
                                        {row.subject_code} — {row.subject_name}
                                    </td>
                                    <td className="px-4 py-3 text-right font-mono text-xs font-semibold">
                                        {row.max_pg} soal
                                    </td>
                                    <td className="px-4 py-3">
                                        <div className="flex justify-end gap-1.5">
                                            <button
                                                type="button"
                                                onClick={() => openEdit(row)}
                                                className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] transition hover:bg-[#EEF2ED] hover:text-[#182019]"
                                            >
                                                <FileEdit className="h-3.5 w-3.5" strokeWidth={1.75} />
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => setDeleteTarget(row)}
                                                className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#F8CACA] text-[#C82828] transition hover:bg-[#FDECEC]"
                                            >
                                                <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>

                <Pagination paginator={banks} />
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={editing ? `Edit Bank Adaptif: ${editing.code}` : 'Tambah Bank Soal Adaptif'}
            >
                <form onSubmit={handleSubmit} className="space-y-4">
                    <div>
                        <label className="mb-1 block text-xs font-semibold text-[#182019]">Kode</label>
                        <input
                            type="text"
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value.toUpperCase())}
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm uppercase focus:border-[#54A042] focus:outline-none"
                            required
                        />
                        {form.errors.code && <p className="mt-1 text-xs text-[#C82828]">{form.errors.code}</p>}
                    </div>

                    <div>
                        <label className="mb-1 block text-xs font-semibold text-[#182019]">Nama Bank Adaptif</label>
                        <input
                            type="text"
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                            required
                        />
                        {form.errors.name && <p className="mt-1 text-xs text-[#C82828]">{form.errors.name}</p>}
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
                    </div>

                    <div>
                        <label className="mb-1 block text-xs font-semibold text-[#182019]">Batas Maksimum PG</label>
                        <input
                            type="number"
                            min={1}
                            max={500}
                            value={form.data.max_pg}
                            onChange={(e) => form.setData('max_pg', Number(e.target.value) || 40)}
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                            required
                        />
                    </div>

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
                            {form.processing ? 'Menyimpan...' : 'Simpan'}
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={deleteTarget !== null}
                onClose={() => setDeleteTarget(null)}
                onConfirm={handleDelete}
                processing={deleting}
                title="Hapus Bank Soal Adaptif"
                message={`Bank adaptif ${deleteTarget?.name ?? ''} akan dihapus. Lanjutkan?`}
            />
        </StaffLayout>
    );
}
