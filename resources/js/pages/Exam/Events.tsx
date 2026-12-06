import { Head, router, useForm } from '@inertiajs/react';
import { CalendarRange, FileEdit, Plus, Search, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { Pagination } from '@/components/Pagination';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator } from '@/types';

interface ExamEventRow {
    id: string;
    name: string;
    schedule_count: number;
    created_at: string;
}

interface EventsProps {
    events: Paginator<ExamEventRow>;
    filters: { search: string };
}

export default function ExamEvents({ events, filters }: EventsProps) {
    const [search, setSearch] = useState(filters.search);
    const [modalOpen, setModalOpen] = useState(false);
    const [editing, setEditing] = useState<ExamEventRow | null>(null);
    const [deleteTarget, setDeleteTarget] = useState<ExamEventRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const form = useForm({ name: '' });

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get('/events', { search }, { preserveState: true, replace: true });
    }

    function openCreate() {
        setEditing(null);
        form.setData('name', '');
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(row: ExamEventRow) {
        setEditing(row);
        form.setData('name', row.name);
        form.clearErrors();
        setModalOpen(true);
    }

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        if (editing) {
            form.put(`/events/${editing.id}`, { onSuccess: () => setModalOpen(false) });
        } else {
            form.post('/events', { onSuccess: () => setModalOpen(false) });
        }
    }

    function handleDelete() {
        if (!deleteTarget) return;
        setDeleting(true);
        router.delete(`/events/${deleteTarget.id}`, {
            onFinish: () => {
                setDeleting(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout title="Event Ujian">
            <Head title="Event Ujian" />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <form onSubmit={applyFilter} className="flex flex-1 flex-wrap items-center gap-2.5">
                    <div className="relative min-w-[200px] flex-1 max-w-xs">
                        <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]" />
                        <input
                            type="text"
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            placeholder="Cari nama event ujian..."
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white pr-3 pl-9 text-sm text-[#182019] focus:border-[#54A042] focus:outline-none"
                        />
                    </div>
                    <button
                        type="submit"
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3.5 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                    >
                        Cari
                    </button>
                </form>

                <button
                    type="button"
                    onClick={openCreate}
                    className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                >
                    <Plus className="h-4 w-4" strokeWidth={1.75} />
                    Buat Event Ujian
                </button>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED]/70 text-xs font-semibold uppercase tracking-wide text-[#526055]">
                        <tr>
                            <th className="px-4 py-3">Nama Event</th>
                            <th className="px-4 py-3">Jadwal Terkait</th>
                            <th className="px-4 py-3">Dibuat</th>
                            <th className="px-4 py-3 text-right">Aksi</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[#DCE2DA]">
                        {events.data.length === 0 ? (
                            <tr>
                                <td colSpan={4} className="px-4 py-10 text-center text-sm text-[#526055]">
                                    Belum ada event ujian. Contoh: PAS Ganjil 2026/2027 atau Try Out TKA.
                                </td>
                            </tr>
                        ) : (
                            events.data.map((ev) => (
                                <tr key={ev.id} className="hover:bg-[#F7F8F6]/70">
                                    <td className="px-4 py-3 font-semibold text-[#182019]">
                                        <span className="inline-flex items-center gap-2">
                                            <CalendarRange className="h-4 w-4 text-[#54A042]" strokeWidth={1.75} />
                                            {ev.name}
                                        </span>
                                    </td>
                                    <td className="px-4 py-3">
                                        <StatusBadge tone="neutral">{ev.schedule_count} jadwal</StatusBadge>
                                    </td>
                                    <td className="px-4 py-3 font-mono text-xs text-[#526055]">{ev.created_at}</td>
                                    <td className="px-4 py-3">
                                        <div className="flex justify-end gap-1.5">
                                            <button
                                                type="button"
                                                onClick={() => openEdit(ev)}
                                                className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] hover:bg-[#EEF2ED] hover:text-[#182019]"
                                            >
                                                <FileEdit className="h-3.5 w-3.5" strokeWidth={1.75} />
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => setDeleteTarget(ev)}
                                                className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#F8CACA] text-[#C82828] hover:bg-[#FDECEC]"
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

                <Pagination paginator={events} />
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={editing ? 'Edit Event Ujian' : 'Buat Event Ujian Baru'}
            >
                <form onSubmit={handleSubmit} className="space-y-4">
                    <div>
                        <label className="mb-1 block text-xs font-semibold text-[#182019]">Nama Event Ujian</label>
                        <input
                            type="text"
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            placeholder="Penilaian Akhir Semester Ganjil 2026/2027"
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                            required
                        />
                        {form.errors.name && <p className="mt-1 text-xs text-[#C82828]">{form.errors.name}</p>}
                    </div>
                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-3">
                        <button
                            type="button"
                            onClick={() => setModalOpen(false)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-4 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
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
                title="Hapus Event Ujian"
                message={`Event "${deleteTarget?.name ?? ''}" akan dihapus (jadwal terkait tetap aman). Lanjutkan?`}
            />
        </StaffLayout>
    );
}
