import { Head, Link, router, useForm } from '@inertiajs/react';
import {
    FileSpreadsheet,
    KeyRound,
    Pencil,
    Plus,
    Printer,
    Search,
    ShieldAlert,
    ShieldCheck,
    ShieldOff,
    Trash2,
} from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { Pagination } from '@/components/Pagination';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator } from '@/types';

interface ReferenceOption {
    id: string;
    code?: string;
    name: string;
}

interface StudentRow {
    id: string;
    exam_number: string;
    name: string;
    session_number: number;
    religion_id: string;
    religion_name: string;
    department_id: string;
    department_name: string;
    status: 'active' | 'suspended';
    block_reason: string | null;
    antiblock: boolean;
    has_active_session: boolean;
}

interface StudentsProps {
    students: Paginator<StudentRow>;
    religions: ReferenceOption[];
    departments: ReferenceOption[];
    groups: ReferenceOption[];
    canManage: boolean;
    filters: {
        search: string;
        session_number: number | null;
        department_id: string | null;
        group_id: string | null;
        status: string;
    };
}

export default function Students({ students, religions, departments, groups, canManage, filters }: StudentsProps) {
    const [search, setSearch] = useState(filters.search);
    const [sessionFilter, setSessionFilter] = useState(filters.session_number ? String(filters.session_number) : '');
    const [deptFilter, setDeptFilter] = useState(filters.department_id ?? '');
    const [groupFilter, setGroupFilter] = useState(filters.group_id ?? '');
    const [statusFilter, setStatusFilter] = useState(filters.status);
    const [selectedIds, setSelectedIds] = useState<string[]>([]);

    const [modalOpen, setModalOpen] = useState(false);
    const [editing, setEditing] = useState<StudentRow | null>(null);
    const [importOpen, setImportOpen] = useState(false);
    const [deleteTarget, setDeleteTarget] = useState<StudentRow | null>(null);
    const [resetConfirmOpen, setResetConfirmOpen] = useState(false);
    const [processingAction, setProcessingAction] = useState(false);

    const form = useForm({
        exam_number: '',
        name: '',
        session_number: 1,
        religion_id: religions[0]?.id ?? '',
        department_id: departments[0]?.id ?? '',
        password: '',
        antiblock: false,
    });

    const importForm = useForm<{ file: File | null }>({ file: null });

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get(
            '/students',
            {
                search: search || undefined,
                session_number: sessionFilter || undefined,
                department_id: deptFilter || undefined,
                group_id: groupFilter || undefined,
                status: statusFilter || undefined,
            },
            { preserveState: true, replace: true },
        );
    }

    function openCreate() {
        setEditing(null);
        form.setData({
            exam_number: '',
            name: '',
            session_number: 1,
            religion_id: religions[0]?.id ?? '',
            department_id: departments[0]?.id ?? '',
            password: '',
            antiblock: false,
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(student: StudentRow) {
        setEditing(student);
        form.setData({
            exam_number: student.exam_number,
            name: student.name,
            session_number: student.session_number,
            religion_id: student.religion_id,
            department_id: student.department_id,
            password: '',
            antiblock: student.antiblock,
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function handleSave(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            session_number: Number(data.session_number),
            password: editing && !data.password ? null : data.password,
        }));
        if (editing) {
            form.put(`/students/${editing.id}`, {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        } else {
            form.post('/students', {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        }
    }

    function handleImport(event: FormEvent) {
        event.preventDefault();
        importForm.post('/students/import', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                setImportOpen(false);
                importForm.reset();
            },
        });
    }

    function confirmDelete() {
        if (!deleteTarget) return;
        setProcessingAction(true);
        router.delete(`/students/${deleteTarget.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setProcessingAction(false);
                setDeleteTarget(null);
            },
        });
    }

    function confirmResetSelected() {
        setProcessingAction(true);
        router.post(
            '/students/reset-login',
            { ids: selectedIds },
            {
                preserveScroll: true,
                onFinish: () => {
                    setProcessingAction(false);
                    setResetConfirmOpen(false);
                    setSelectedIds([]);
                },
            },
        );
    }

    const cardsParams = new URLSearchParams();
    if (sessionFilter) cardsParams.set('session_number', sessionFilter);
    if (deptFilter) cardsParams.set('department_id', deptFilter);
    if (groupFilter) cardsParams.set('group_id', groupFilter);
    if (selectedIds.length > 0) cardsParams.set('ids', selectedIds.join(','));
    const cardsHref = `/students/cards${cardsParams.toString() ? `?${cardsParams.toString()}` : ''}`;

    const allChecked = students.data.length > 0 && students.data.every((s) => selectedIds.includes(s.id));

    return (
        <StaffLayout
            title="Data Peserta & Kartu Ujian"
            actions={
                <div className="flex flex-wrap items-center gap-2">
                    <Link
                        href={cardsHref}
                        className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 py-1.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                    >
                        <Printer className="h-3.5 w-3.5 text-[#54A042]" strokeWidth={1.75} />
                        <span>Cetak Kartu A4</span>
                    </Link>
                    {canManage && (
                        <>
                            <button
                                type="button"
                                onClick={() => setImportOpen(true)}
                                className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 py-1.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                            >
                                <FileSpreadsheet className="h-3.5 w-3.5 text-[#54A042]" strokeWidth={1.75} />
                                <span>Import Excel</span>
                            </button>
                            <button
                                type="button"
                                onClick={openCreate}
                                className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                            >
                                <Plus className="h-3.5 w-3.5" strokeWidth={1.75} />
                                <span>Tambah Peserta</span>
                            </button>
                        </>
                    )}
                </div>
            }
        >
            <Head title="Data Peserta — DiniyahCBT" />

            <div className="rounded-xl border border-[#DCE2DA] bg-white">
                <div className="space-y-3 border-b border-[#DCE2DA] px-5 py-4">
                    <form onSubmit={applyFilter} className="flex flex-wrap items-center gap-2">
                        <div className="relative w-56">
                            <Search
                                className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]"
                                strokeWidth={1.75}
                            />
                            <input
                                type="text"
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                placeholder="No. ujian atau nama..."
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] pr-3 pl-9 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                        </div>
                        <select
                            value={sessionFilter}
                            onChange={(e) => setSessionFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-2.5 text-xs"
                        >
                            <option value="">Semua Sesi</option>
                            {[1, 2, 3, 4].map((n) => (
                                <option key={n} value={n}>
                                    Sesi {n}
                                </option>
                            ))}
                        </select>
                        <select
                            value={deptFilter}
                            onChange={(e) => setDeptFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-2.5 text-xs"
                        >
                            <option value="">Semua Jurusan</option>
                            {departments.map((d) => (
                                <option key={d.id} value={d.id}>
                                    {d.name}
                                </option>
                            ))}
                        </select>
                        <select
                            value={groupFilter}
                            onChange={(e) => setGroupFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-2.5 text-xs"
                        >
                            <option value="">Semua Kelas/Grup</option>
                            {groups.map((g) => (
                                <option key={g.id} value={g.id}>
                                    {g.name}
                                </option>
                            ))}
                        </select>
                        <select
                            value={statusFilter}
                            onChange={(e) => setStatusFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-2.5 text-xs"
                        >
                            <option value="">Semua Status</option>
                            <option value="active">Aktif</option>
                            <option value="suspended">Terblokir</option>
                        </select>
                        <button
                            type="submit"
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                        >
                            Filter
                        </button>
                    </form>

                    {selectedIds.length > 0 && (
                        <div className="flex flex-wrap items-center gap-2 pt-1">
                            <button
                                type="button"
                                onClick={() => setResetConfirmOpen(true)}
                                className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                            >
                                <KeyRound className="h-3.5 w-3.5 text-[#54A042]" strokeWidth={1.75} />
                                <span>Reset Login {selectedIds.length} Peserta</span>
                            </button>
                            {canManage && (
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post(
                                            '/students/bulk-delete',
                                            { ids: selectedIds },
                                            { preserveScroll: true, onSuccess: () => setSelectedIds([]) },
                                        )
                                    }
                                    className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#C82828] bg-[#FDECEC] px-3 text-xs font-semibold text-[#961B1B]"
                                >
                                    <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    <span>Hapus {selectedIds.length} Terpilih</span>
                                </button>
                            )}
                        </div>
                    )}
                </div>

                <div className="overflow-x-auto">
                    <table className="w-full min-w-[920px] text-left text-sm">
                        <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                            <tr>
                                <th className="w-10 px-4 py-3">
                                    <input
                                        type="checkbox"
                                        checked={allChecked}
                                        onChange={(e) =>
                                            setSelectedIds(e.target.checked ? students.data.map((s) => s.id) : [])
                                        }
                                        className="h-4 w-4 accent-[#54A042]"
                                    />
                                </th>
                                <th className="px-4 py-3">No. Ujian</th>
                                <th className="px-4 py-3">Nama Peserta</th>
                                <th className="px-4 py-3">Sesi & Jurusan</th>
                                <th className="px-4 py-3">Status</th>
                                <th className="px-4 py-3">Antiblock</th>
                                <th className="px-5 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#DCE2DA]">
                            {students.data.length === 0 ? (
                                <tr>
                                    <td colSpan={7} className="px-5 py-10 text-center text-xs text-[#526055]">
                                        Tidak ada peserta sesuai filter yang dipilih.
                                    </td>
                                </tr>
                            ) : (
                                students.data.map((s) => (
                                    <tr key={s.id} className="hover:bg-[#F7F8F6]">
                                        <td className="px-4 py-3">
                                            <input
                                                type="checkbox"
                                                checked={selectedIds.includes(s.id)}
                                                onChange={(e) =>
                                                    setSelectedIds((prev) =>
                                                        e.target.checked
                                                            ? [...prev, s.id]
                                                            : prev.filter((id) => id !== s.id),
                                                    )
                                                }
                                                className="h-4 w-4 accent-[#54A042]"
                                            />
                                        </td>
                                        <td className="px-4 py-3 font-mono text-xs font-semibold text-[#182019]">
                                            <div>{s.exam_number}</div>
                                            {s.has_active_session && (
                                                <div className="mt-0.5 text-[11px] font-medium text-[#2563EB]">
                                                    Sesi Login Aktif
                                                </div>
                                            )}
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="font-medium text-[#182019]">{s.name}</div>
                                            <div className="text-xs text-[#526055]">{s.religion_name}</div>
                                        </td>
                                        <td className="px-4 py-3 text-xs">
                                            <div className="font-semibold text-[#182019]">Sesi {s.session_number}</div>
                                            <div className="text-[#526055]">{s.department_name}</div>
                                        </td>
                                        <td className="px-4 py-3">
                                            {s.status === 'active' ? (
                                                <StatusBadge tone="emerald">Aktif</StatusBadge>
                                            ) : (
                                                <div>
                                                    <StatusBadge tone="crimson">Terblokir</StatusBadge>
                                                    {s.block_reason && (
                                                        <div className="mt-1 max-w-[180px] truncate text-[11px] text-[#961B1B]">
                                                            {s.block_reason}
                                                        </div>
                                                    )}
                                                </div>
                                            )}
                                        </td>
                                        <td className="px-4 py-3">
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.post(
                                                        `/students/${s.id}/toggle-antiblock`,
                                                        {},
                                                        { preserveScroll: true },
                                                    )
                                                }
                                                className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2 py-1 text-xs font-semibold hover:bg-[#EEF2ED]"
                                            >
                                                {s.antiblock ? (
                                                    <>
                                                        <ShieldCheck
                                                            className="h-3.5 w-3.5 text-[#54A042]"
                                                            strokeWidth={1.75}
                                                        />
                                                        <span className="text-[#2E6B20]">Kebal Blokir</span>
                                                    </>
                                                ) : (
                                                    <>
                                                        <ShieldOff
                                                            className="h-3.5 w-3.5 text-[#526055]"
                                                            strokeWidth={1.75}
                                                        />
                                                        <span className="text-[#526055]">Standar</span>
                                                    </>
                                                )}
                                            </button>
                                        </td>
                                        <td className="px-5 py-3 text-right">
                                            <div className="inline-flex items-center gap-1.5">
                                                {s.status === 'suspended' ? (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            router.post(
                                                                `/students/${s.id}/unblock`,
                                                                {},
                                                                { preserveScroll: true },
                                                            )
                                                        }
                                                        className="inline-flex items-center gap-1 rounded-md bg-[#54A042] px-2.5 py-1 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                                    >
                                                        Unblock
                                                    </button>
                                                ) : (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            router.post(
                                                                `/students/${s.id}/suspend`,
                                                                { block_reason: 'Diblokir oleh proktor/admin' },
                                                                { preserveScroll: true },
                                                            )
                                                        }
                                                        className="inline-flex items-center gap-1 rounded-md border border-[#D97706] bg-white px-2.5 py-1 text-xs font-semibold text-[#92400E] hover:bg-[#FEF3C7]"
                                                    >
                                                        <ShieldAlert className="h-3 w-3" strokeWidth={1.75} />
                                                        <span>Blokir</span>
                                                    </button>
                                                )}
                                                {s.has_active_session && (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            router.post(
                                                                '/students/reset-login',
                                                                { ids: [s.id] },
                                                                { preserveScroll: true },
                                                            )
                                                        }
                                                        className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold hover:bg-[#EEF2ED]"
                                                    >
                                                        Reset Login
                                                    </button>
                                                )}
                                                {canManage && (
                                                    <>
                                                        <button
                                                            type="button"
                                                            onClick={() => openEdit(s)}
                                                            className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold hover:bg-[#EEF2ED]"
                                                        >
                                                            <Pencil className="h-3 w-3" strokeWidth={1.75} />
                                                            <span>Edit</span>
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => setDeleteTarget(s)}
                                                            className="inline-flex items-center gap-1 rounded-md border border-[#C82828] bg-white px-2.5 py-1 text-xs font-semibold text-[#C82828] hover:bg-[#FDECEC]"
                                                        >
                                                            <Trash2 className="h-3 w-3" strokeWidth={1.75} />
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
                <Pagination paginator={students} />
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={`${editing ? 'Edit' : 'Tambah'} Peserta Ujian`}
                maxWidthClass="max-w-lg"
            >
                <form onSubmit={handleSave} className="space-y-4">
                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                        <div className="sm:col-span-2">
                            <label htmlFor="stu_no" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                                Nomor Ujian
                            </label>
                            <input
                                id="stu_no"
                                type="text"
                                value={form.data.exam_number}
                                onChange={(e) => form.setData('exam_number', e.target.value)}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                            />
                            {form.errors.exam_number && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.exam_number}</p>
                            )}
                        </div>
                        <div>
                            <label htmlFor="stu_sesi" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                                Sesi
                            </label>
                            <input
                                id="stu_sesi"
                                type="number"
                                min={1}
                                max={10}
                                value={form.data.session_number}
                                onChange={(e) => form.setData('session_number', Number(e.target.value))}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                            />
                        </div>
                    </div>

                    <div>
                        <label htmlFor="stu_name" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Nama Lengkap Peserta
                        </label>
                        <input
                            id="stu_name"
                            type="text"
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {form.errors.name && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.name}</p>
                        )}
                    </div>

                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                        <div>
                            <label htmlFor="stu_rel" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                                Agama
                            </label>
                            <select
                                id="stu_rel"
                                value={form.data.religion_id}
                                onChange={(e) => form.setData('religion_id', e.target.value)}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm"
                            >
                                {religions.map((r) => (
                                    <option key={r.id} value={r.id}>
                                        {r.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label htmlFor="stu_dept" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                                Jurusan
                            </label>
                            <select
                                id="stu_dept"
                                value={form.data.department_id}
                                onChange={(e) => form.setData('department_id', e.target.value)}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm"
                            >
                                {departments.map((d) => (
                                    <option key={d.id} value={d.id}>
                                        {d.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                    </div>

                    <div>
                        <label htmlFor="stu_pw" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            {editing
                                ? 'Kata Sandi / PIN Baru (kosongkan jika tetap)'
                                : 'Kata Sandi / PIN Kartu (min. 4 karakter)'}
                        </label>
                        <input
                            id="stu_pw"
                            type="text"
                            value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {form.errors.password && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.password}</p>
                        )}
                    </div>

                    <label className="flex cursor-pointer items-center gap-2 text-xs text-[#182019]">
                        <input
                            type="checkbox"
                            checked={form.data.antiblock}
                            onChange={(e) => form.setData('antiblock', e.target.checked)}
                            className="h-4 w-4 accent-[#54A042]"
                        />
                        <span>Aktifkan pengecualian antiblock (tidak otomatis terblokir saat pindah tab)</span>
                    </label>

                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-4">
                        <button
                            type="button"
                            onClick={() => setModalOpen(false)}
                            className="rounded-lg border border-[#DCE2DA] px-4 py-2 text-xs font-semibold text-[#182019]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            {form.processing ? 'Menyimpan...' : 'Simpan'}
                        </button>
                    </div>
                </form>
            </Modal>

            <Modal
                open={importOpen}
                onClose={() => setImportOpen(false)}
                title="Import Peserta dari Excel"
                subtitle="Kolom A = Sesi | B = No. Ujian | C = Nama | D = PIN/Password | E = Kode Jurusan | F = Kode Agama."
            >
                <form onSubmit={handleImport} className="space-y-4">
                    <input
                        type="file"
                        accept=".xlsx,.xls"
                        onChange={(e) => importForm.setData('file', e.target.files?.[0] ?? null)}
                        className="block w-full rounded-lg border border-[#DCE2DA] p-2 text-xs"
                    />
                    {importForm.errors.file && (
                        <p className="text-xs font-medium text-[#C82828]">{importForm.errors.file}</p>
                    )}
                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-4">
                        <button
                            type="button"
                            onClick={() => setImportOpen(false)}
                            className="rounded-lg border border-[#DCE2DA] px-4 py-2 text-xs font-semibold text-[#182019]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={importForm.processing}
                            className="rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            Mulai Import
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={Boolean(deleteTarget)}
                onClose={() => setDeleteTarget(null)}
                onConfirm={confirmDelete}
                processing={processingAction}
                title="Hapus Data Peserta?"
                message={`Peserta "${deleteTarget?.name ?? ''}" (${deleteTarget?.exam_number ?? ''}) akan dihapus.`}
            />

            <ConfirmDialog
                open={resetConfirmOpen}
                onClose={() => setResetConfirmOpen(false)}
                onConfirm={confirmResetSelected}
                processing={processingAction}
                confirmLabel="Reset Login"
                title="Reset Sesi Login Peserta?"
                message={`Kunci sesi perangkat milik ${selectedIds.length} peserta terpilih akan dihapus agar mereka dapat masuk kembali.`}
            />
        </StaffLayout>
    );
}
