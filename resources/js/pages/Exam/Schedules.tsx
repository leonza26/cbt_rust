import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { Activity, CalendarClock, FileEdit, Plus, Printer, Search, Trash2, Users } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { Pagination } from '@/components/Pagination';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator, SharedPageProps } from '@/types';

interface EventOption {
    id: string;
    name: string;
}

interface BankOption {
    id: string;
    code: string;
    subject_name: string;
}

interface GroupOption {
    id: string;
    name: string;
}

interface ScheduleRow {
    id: string;
    alias: string;
    event_id: string | null;
    event_name: string | null;
    exam_date: string;
    start_time: string;
    duration_minutes: number;
    min_test_minutes: number;
    status: 'inactive' | 'active' | 'finished';
    active_session: number;
    view_result: boolean;
    shuffle_questions: boolean;
    shuffle_options: boolean;
    require_token: boolean;
    max_tab_leaves: number;
    seb_required: boolean;
    seb_browser_key: string | null;
    question_banks: BankOption[];
    groups: GroupOption[];
    student_exam_count: number;
}

interface SchedulesProps {
    schedules: Paginator<ScheduleRow>;
    events: EventOption[];
    questionBanks: BankOption[];
    groups: GroupOption[];
    filters: { search: string; event_id: string; status: string };
}

const STATUS_BADGE: Record<ScheduleRow['status'], { label: string; tone: 'neutral' | 'emerald' | 'blue' }> = {
    inactive: { label: 'Nonaktif', tone: 'neutral' },
    active: { label: 'Aktif', tone: 'emerald' },
    finished: { label: 'Selesai', tone: 'blue' },
};

export default function ExamSchedules({ schedules, events, questionBanks, groups, filters }: SchedulesProps) {
    const { props } = usePage<SharedPageProps>();
    const isAdmin = props.authUser?.role === 'admin';

    const [search, setSearch] = useState(filters.search);
    const [eventFilter, setEventFilter] = useState(filters.event_id);
    const [statusFilter, setStatusFilter] = useState(filters.status);
    const [modalOpen, setModalOpen] = useState(false);
    const [editing, setEditing] = useState<ScheduleRow | null>(null);
    const [deleteTarget, setDeleteTarget] = useState<ScheduleRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const form = useForm<{
        alias: string;
        event_id: string;
        exam_date: string;
        start_time: string;
        duration_minutes: number;
        min_test_minutes: number;
        active_session: number;
        view_result: boolean;
        shuffle_questions: boolean;
        shuffle_options: boolean;
        require_token: boolean;
        max_tab_leaves: number;
        seb_required: boolean;
        seb_browser_key: string;
        question_bank_ids: string[];
        group_ids: string[];
    }>({
        alias: '',
        event_id: '',
        exam_date: new Date().toISOString().slice(0, 10),
        start_time: '07:30',
        duration_minutes: 90,
        min_test_minutes: 0,
        active_session: 1,
        view_result: false,
        shuffle_questions: true,
        shuffle_options: true,
        require_token: true,
        max_tab_leaves: 3,
        seb_required: false,
        seb_browser_key: '',
        question_bank_ids: [],
        group_ids: [],
    });

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get(
            '/schedules',
            { search, event_id: eventFilter, status: statusFilter },
            { preserveState: true, replace: true },
        );
    }

    function openCreate() {
        setEditing(null);
        form.setData({
            alias: '',
            event_id: events[0]?.id ?? '',
            exam_date: new Date().toISOString().slice(0, 10),
            start_time: '07:30',
            duration_minutes: 90,
            min_test_minutes: 0,
            active_session: 1,
            view_result: false,
            shuffle_questions: true,
            shuffle_options: true,
            require_token: true,
            max_tab_leaves: 3,
            seb_required: false,
            seb_browser_key: '',
            question_bank_ids: [],
            group_ids: [],
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(row: ScheduleRow) {
        setEditing(row);
        form.setData({
            alias: row.alias,
            event_id: row.event_id ?? '',
            exam_date: row.exam_date,
            start_time: row.start_time,
            duration_minutes: row.duration_minutes,
            min_test_minutes: row.min_test_minutes,
            active_session: row.active_session,
            view_result: row.view_result,
            shuffle_questions: row.shuffle_questions,
            shuffle_options: row.shuffle_options,
            require_token: row.require_token,
            max_tab_leaves: row.max_tab_leaves,
            seb_required: row.seb_required,
            seb_browser_key: row.seb_browser_key ?? '',
            question_bank_ids: row.question_banks.map((b) => b.id),
            group_ids: row.groups.map((g) => g.id),
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function toggleSelection(field: 'question_bank_ids' | 'group_ids', id: string) {
        const list = form.data[field];
        form.setData(field, list.includes(id) ? list.filter((x) => x !== id) : [...list, id]);
    }

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            event_id: data.event_id || null,
            seb_browser_key: data.seb_browser_key.trim() || null,
        }));
        if (editing) {
            form.put(`/schedules/${editing.id}`, { onSuccess: () => setModalOpen(false) });
        } else {
            form.post('/schedules', { onSuccess: () => setModalOpen(false) });
        }
    }

    function handleDelete() {
        if (!deleteTarget) return;
        setDeleting(true);
        router.delete(`/schedules/${deleteTarget.id}`, {
            onFinish: () => {
                setDeleting(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout title="Jadwal & Sesi Ujian">
            <Head title="Jadwal & Sesi Ujian" />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <form onSubmit={applyFilter} className="flex flex-1 flex-wrap items-center gap-2.5">
                    <div className="relative min-w-[180px] flex-1 max-w-xs">
                        <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]" />
                        <input
                            type="text"
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            placeholder="Cari kode/alias jadwal..."
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white pr-3 pl-9 text-sm text-[#182019] focus:border-[#54A042] focus:outline-none"
                        />
                    </div>
                    <select
                        value={eventFilter}
                        onChange={(e) => setEventFilter(e.target.value)}
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-2.5 text-xs text-[#182019]"
                    >
                        <option value="">Semua Event</option>
                        {events.map((ev) => (
                            <option key={ev.id} value={ev.id}>
                                {ev.name}
                            </option>
                        ))}
                    </select>
                    <select
                        value={statusFilter}
                        onChange={(e) => setStatusFilter(e.target.value)}
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-2.5 text-xs text-[#182019]"
                    >
                        <option value="">Semua Status</option>
                        <option value="active">Aktif</option>
                        <option value="inactive">Nonaktif</option>
                        <option value="finished">Selesai</option>
                    </select>
                    <button
                        type="submit"
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3.5 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                    >
                        Filter
                    </button>
                </form>

                {isAdmin && (
                    <button
                        type="button"
                        onClick={openCreate}
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                    >
                        <Plus className="h-4 w-4" strokeWidth={1.75} />
                        Buat Jadwal Ujian
                    </button>
                )}
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[820px] text-left text-sm">
                        <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED]/70 text-xs font-semibold uppercase tracking-wide text-[#526055]">
                            <tr>
                                <th className="px-4 py-3">Jadwal &amp; Event</th>
                                <th className="px-4 py-3">Waktu</th>
                                <th className="px-4 py-3">Bank Soal</th>
                                <th className="px-4 py-3">Sesi Aktif</th>
                                <th className="px-4 py-3">Status</th>
                                <th className="px-4 py-3 text-right">Aksi &amp; Kontrol</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#DCE2DA]">
                            {schedules.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-sm text-[#526055]">
                                        Belum ada jadwal ujian. Klik &ldquo;Buat Jadwal Ujian&rdquo; untuk mengatur
                                        sesi.
                                    </td>
                                </tr>
                            ) : (
                                schedules.data.map((row) => {
                                    const badge = STATUS_BADGE[row.status];
                                    return (
                                        <tr key={row.id} className="hover:bg-[#F7F8F6]/70">
                                            <td className="px-4 py-3">
                                                <div className="font-mono text-xs font-bold text-[#182019]">
                                                    {row.alias}
                                                </div>
                                                <div className="text-xs text-[#526055]">
                                                    {row.event_name ?? 'Mandiri (Tanpa Event)'}
                                                </div>
                                            </td>
                                            <td className="px-4 py-3 font-mono text-xs text-[#182019]">
                                                <div>
                                                    {row.exam_date} • {row.start_time}
                                                </div>
                                                <div className="text-[#526055]">
                                                    {row.duration_minutes} menit ({row.student_exam_count} peserta)
                                                </div>
                                            </td>
                                            <td className="px-4 py-3">
                                                <div className="flex flex-wrap gap-1">
                                                    {row.question_banks.map((b) => (
                                                        <StatusBadge key={b.id} tone="neutral">
                                                            {b.code}
                                                        </StatusBadge>
                                                    ))}
                                                </div>
                                            </td>
                                            <td className="px-4 py-3">
                                                <select
                                                    value={row.active_session}
                                                    onChange={(e) =>
                                                        router.post(
                                                            `/schedules/${row.id}/session`,
                                                            { active_session: Number(e.target.value) },
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                    className="h-8 rounded border border-[#DCE2DA] bg-white px-2 font-mono text-xs font-semibold"
                                                >
                                                    {[1, 2, 3, 4].map((s) => (
                                                        <option key={s} value={s}>
                                                            Sesi {s}
                                                        </option>
                                                    ))}
                                                </select>
                                            </td>
                                            <td className="px-4 py-3">
                                                <select
                                                    value={row.status}
                                                    onChange={(e) =>
                                                        router.post(
                                                            `/schedules/${row.id}/status`,
                                                            { status: e.target.value },
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                    className={`h-8 rounded border px-2 text-xs font-semibold ${
                                                        badge.tone === 'emerald'
                                                            ? 'border-[#CFE3C9] bg-[#EAF4E7] text-[#2E6B20]'
                                                            : badge.tone === 'blue'
                                                              ? 'border-[#BFDBFE] bg-[#EFF6FF] text-[#1D4ED8]'
                                                              : 'border-[#DCE2DA] bg-[#EEF2ED] text-[#526055]'
                                                    }`}
                                                >
                                                    <option value="inactive">Nonaktif</option>
                                                    <option value="active">Aktif</option>
                                                    <option value="finished">Selesai</option>
                                                </select>
                                            </td>
                                            <td className="px-4 py-3">
                                                <div className="flex flex-wrap items-center justify-end gap-1.5">
                                                    <Link
                                                        href={`/schedules/${row.id}/sessions`}
                                                        title="Atur Peserta Sesi"
                                                        className="inline-flex h-8 items-center gap-1 rounded-lg border border-[#DCE2DA] px-2.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                    >
                                                        <Users className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                        Sesi
                                                    </Link>
                                                    <Link
                                                        href={`/proktor/monitor?schedule_id=${row.id}`}
                                                        title="Buka Live Monitor"
                                                        className="inline-flex h-8 items-center gap-1 rounded-lg bg-[#EAF4E7] px-2.5 text-xs font-semibold text-[#2E6B20] hover:bg-[#D7EAD2]"
                                                    >
                                                        <Activity className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                        Monitor
                                                    </Link>
                                                    <Link
                                                        href={`/proktor/schedules/${row.id}/attendance`}
                                                        title="Absensi & Berita Acara"
                                                        className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] hover:bg-[#EEF2ED]"
                                                    >
                                                        <Printer className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    </Link>
                                                    {isAdmin && (
                                                        <>
                                                            <button
                                                                type="button"
                                                                onClick={() => openEdit(row)}
                                                                className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] hover:bg-[#EEF2ED]"
                                                            >
                                                                <FileEdit className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                            </button>
                                                            <button
                                                                type="button"
                                                                onClick={() => setDeleteTarget(row)}
                                                                className="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-[#F8CACA] text-[#C82828] hover:bg-[#FDECEC]"
                                                            >
                                                                <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                            </button>
                                                        </>
                                                    )}
                                                </div>
                                            </td>
                                        </tr>
                                    );
                                })
                            )}
                        </tbody>
                    </table>
                </div>

                <Pagination paginator={schedules} />
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={editing ? `Edit Jadwal: ${editing.alias}` : 'Buat Jadwal Ujian Baru'}
                subtitle="Tentukan waktu, paket bank soal, kelompok peserta, dan keamanan ExamBrowser."
                maxWidthClass="max-w-3xl"
            >
                <form onSubmit={handleSubmit} className="space-y-4">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">
                                Kode / Alias Jadwal
                            </label>
                            <input
                                type="text"
                                value={form.data.alias}
                                onChange={(e) => form.setData('alias', e.target.value.toUpperCase())}
                                placeholder="PAS-ARB-XII-S1"
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm uppercase focus:border-[#54A042] focus:outline-none"
                                required
                            />
                            {form.errors.alias && <p className="mt-1 text-xs text-[#C82828]">{form.errors.alias}</p>}
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">Event Ujian</label>
                            <select
                                value={form.data.event_id}
                                onChange={(e) => form.setData('event_id', e.target.value)}
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-3 text-sm focus:border-[#54A042] focus:outline-none"
                            >
                                <option value="">Tanpa Event</option>
                                {events.map((ev) => (
                                    <option key={ev.id} value={ev.id}>
                                        {ev.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">Tanggal Ujian</label>
                            <input
                                type="date"
                                value={form.data.exam_date}
                                onChange={(e) => form.setData('exam_date', e.target.value)}
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                                required
                            />
                        </div>
                        <div className="grid grid-cols-3 gap-2">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-[#182019]">Jam</label>
                                <input
                                    type="time"
                                    value={form.data.start_time}
                                    onChange={(e) => form.setData('start_time', e.target.value)}
                                    className="h-9 w-full rounded-lg border border-[#DCE2DA] px-2 font-mono text-xs"
                                    required
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-[#182019]">Durasi (m)</label>
                                <input
                                    type="number"
                                    min={5}
                                    max={600}
                                    value={form.data.duration_minutes}
                                    onChange={(e) => form.setData('duration_minutes', Number(e.target.value) || 90)}
                                    className="h-9 w-full rounded-lg border border-[#DCE2DA] px-2 font-mono text-xs"
                                    required
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-[#182019]">Min (m)</label>
                                <input
                                    type="number"
                                    min={0}
                                    max={600}
                                    value={form.data.min_test_minutes}
                                    onChange={(e) => form.setData('min_test_minutes', Number(e.target.value) || 0)}
                                    className="h-9 w-full rounded-lg border border-[#DCE2DA] px-2 font-mono text-xs"
                                />
                            </div>
                        </div>
                    </div>

                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div className="rounded-lg border border-[#DCE2DA] p-3">
                            <div className="mb-2 text-xs font-semibold text-[#182019]">
                                Bank Soal Terkait ({form.data.question_bank_ids.length} dipilih)
                            </div>
                            <div className="max-h-36 space-y-1.5 overflow-y-auto">
                                {questionBanks.map((b) => (
                                    <label key={b.id} className="flex items-center gap-2 text-xs">
                                        <input
                                            type="checkbox"
                                            checked={form.data.question_bank_ids.includes(b.id)}
                                            onChange={() => toggleSelection('question_bank_ids', b.id)}
                                            className="h-3.5 w-3.5 accent-[#54A042]"
                                        />
                                        <span className="font-mono font-semibold">{b.code}</span>
                                        <span className="truncate text-[#526055]">{b.subject_name}</span>
                                    </label>
                                ))}
                            </div>
                            {form.errors.question_bank_ids && (
                                <p className="mt-1 text-xs text-[#C82828]">{form.errors.question_bank_ids}</p>
                            )}
                        </div>

                        <div className="rounded-lg border border-[#DCE2DA] p-3">
                            <div className="mb-2 text-xs font-semibold text-[#182019]">
                                Kelompok / Kelas Target (Kosong = Semua)
                            </div>
                            <div className="max-h-36 space-y-1.5 overflow-y-auto">
                                {groups.map((g) => (
                                    <label key={g.id} className="flex items-center gap-2 text-xs">
                                        <input
                                            type="checkbox"
                                            checked={form.data.group_ids.includes(g.id)}
                                            onChange={() => toggleSelection('group_ids', g.id)}
                                            className="h-3.5 w-3.5 accent-[#54A042]"
                                        />
                                        <span>{g.name}</span>
                                    </label>
                                ))}
                            </div>
                        </div>
                    </div>

                    <div className="grid grid-cols-2 gap-3 rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] p-3 text-xs sm:grid-cols-3">
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={form.data.require_token}
                                onChange={(e) => form.setData('require_token', e.target.checked)}
                                className="h-4 w-4 accent-[#54A042]"
                            />
                            Wajib Token Rilis
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={form.data.shuffle_questions}
                                onChange={(e) => form.setData('shuffle_questions', e.target.checked)}
                                className="h-4 w-4 accent-[#54A042]"
                            />
                            Acak Urutan Soal
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={form.data.shuffle_options}
                                onChange={(e) => form.setData('shuffle_options', e.target.checked)}
                                className="h-4 w-4 accent-[#54A042]"
                            />
                            Acak Opsi PG
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={form.data.view_result}
                                onChange={(e) => form.setData('view_result', e.target.checked)}
                                className="h-4 w-4 accent-[#54A042]"
                            />
                            Tampilkan Nilai Akhir
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={form.data.seb_required}
                                onChange={(e) => form.setData('seb_required', e.target.checked)}
                                className="h-4 w-4 accent-[#54A042]"
                            />
                            Kunci SEB / ExamBrowser
                        </label>
                        <div className="flex items-center gap-2">
                            <CalendarClock className="h-3.5 w-3.5 text-[#526055]" />
                            <span>Batas Tab:</span>
                            <input
                                type="number"
                                min={1}
                                max={20}
                                value={form.data.max_tab_leaves}
                                onChange={(e) => form.setData('max_tab_leaves', Number(e.target.value) || 3)}
                                className="h-7 w-14 rounded border border-[#DCE2DA] bg-white px-2 font-mono text-xs"
                            />
                        </div>
                    </div>

                    {form.data.seb_required && (
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">
                                SEB Config Key / UA Token (Opsional)
                            </label>
                            <input
                                type="text"
                                value={form.data.seb_browser_key}
                                onChange={(e) => form.setData('seb_browser_key', e.target.value)}
                                placeholder="Kosongkan untuk deteksi User-Agent ExamBrowser standar"
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-xs"
                            />
                        </div>
                    )}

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
                            {form.processing ? 'Menyimpan...' : 'Simpan Jadwal'}
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={deleteTarget !== null}
                onClose={() => setDeleteTarget(null)}
                onConfirm={handleDelete}
                processing={deleting}
                title="Hapus Jadwal Ujian"
                message={`Jadwal ${deleteTarget?.alias ?? ''} akan dihapus. Lanjutkan?`}
            />
        </StaffLayout>
    );
}
