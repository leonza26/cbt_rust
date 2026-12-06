import { Head, router, useForm } from '@inertiajs/react';
import { FileSpreadsheet, Pencil, Plus, Search, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { Pagination } from '@/components/Pagination';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator } from '@/types';

interface ReferenceOption {
    id: string;
    code: string;
    name: string;
}

interface TeacherOption {
    id: string;
    name: string;
    email: string;
}

interface SubjectItem {
    id: string;
    code: string;
    name: string;
    all_departments: boolean;
    religion_id: string | null;
    religion: ReferenceOption | null;
    departments: ReferenceOption[];
    correctors: TeacherOption[];
}

interface SubjectsProps {
    subjects: Paginator<SubjectItem>;
    religions: ReferenceOption[];
    departments: ReferenceOption[];
    teachers: TeacherOption[];
    filters: { search: string };
}

export default function Subjects({ subjects, religions, departments, teachers, filters }: SubjectsProps) {
    const [search, setSearch] = useState(filters.search);
    const [selectedIds, setSelectedIds] = useState<string[]>([]);
    const [editing, setEditing] = useState<SubjectItem | null>(null);
    const [modalOpen, setModalOpen] = useState(false);
    const [importOpen, setImportOpen] = useState(false);
    const [deleteTarget, setDeleteTarget] = useState<SubjectItem | null>(null);
    const [bulkDeleteOpen, setBulkDeleteOpen] = useState(false);
    const [processingDelete, setProcessingDelete] = useState(false);

    const form = useForm<{
        code: string;
        name: string;
        all_departments: boolean;
        religion_id: string;
        department_ids: string[];
        corrector_ids: string[];
    }>({
        code: '',
        name: '',
        all_departments: true,
        religion_id: '',
        department_ids: [],
        corrector_ids: [],
    });

    const importForm = useForm<{ file: File | null }>({ file: null });

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get('/subjects', { search }, { preserveState: true, replace: true });
    }

    function openCreate() {
        setEditing(null);
        form.setData({
            code: '',
            name: '',
            all_departments: true,
            religion_id: '',
            department_ids: [],
            corrector_ids: [],
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(subject: SubjectItem) {
        setEditing(subject);
        form.setData({
            code: subject.code,
            name: subject.name,
            all_departments: subject.all_departments,
            religion_id: subject.religion_id ?? '',
            department_ids: subject.departments.map((d) => d.id),
            corrector_ids: subject.correctors.map((t) => t.id),
        });
        form.clearErrors();
        setModalOpen(true);
    }

    function toggleInList(field: 'department_ids' | 'corrector_ids', id: string) {
        const current = form.data[field];
        form.setData(field, current.includes(id) ? current.filter((x) => x !== id) : [...current, id]);
    }

    function handleSave(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            religion_id: data.religion_id || null,
            department_ids: data.all_departments ? [] : data.department_ids,
        }));
        if (editing) {
            form.put(`/subjects/${editing.id}`, {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        } else {
            form.post('/subjects', {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        }
    }

    function handleImport(event: FormEvent) {
        event.preventDefault();
        importForm.post('/subjects/import', {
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
        setProcessingDelete(true);
        router.delete(`/subjects/${deleteTarget.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setProcessingDelete(false);
                setDeleteTarget(null);
            },
        });
    }

    function confirmBulkDelete() {
        setProcessingDelete(true);
        router.post(
            '/subjects/bulk-delete',
            { ids: selectedIds },
            {
                preserveScroll: true,
                onFinish: () => {
                    setProcessingDelete(false);
                    setBulkDeleteOpen(false);
                    setSelectedIds([]);
                },
            },
        );
    }

    const allChecked = subjects.data.length > 0 && subjects.data.every((item) => selectedIds.includes(item.id));

    return (
        <StaffLayout
            title="Master Mata Pelajaran"
            actions={
                <div className="flex items-center gap-2">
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
                        <span>Tambah Mapel</span>
                    </button>
                </div>
            }
        >
            <Head title="Mata Pelajaran — DiniyahCBT" />

            <div className="rounded-xl border border-[#DCE2DA] bg-white">
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#DCE2DA] px-5 py-4">
                    <form onSubmit={applyFilter} className="flex w-full max-w-sm items-center gap-2">
                        <div className="relative flex-1">
                            <Search
                                className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]"
                                strokeWidth={1.75}
                            />
                            <input
                                type="text"
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                placeholder="Cari kode atau nama mata pelajaran..."
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] pr-3 pl-9 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                        </div>
                        <button
                            type="submit"
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                        >
                            Cari
                        </button>
                    </form>

                    {selectedIds.length > 0 && (
                        <button
                            type="button"
                            onClick={() => setBulkDeleteOpen(true)}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#C82828] bg-[#FDECEC] px-3 text-xs font-semibold text-[#961B1B]"
                        >
                            <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                            <span>Hapus {selectedIds.length} Terpilih</span>
                        </button>
                    )}
                </div>

                <div className="overflow-x-auto">
                    <table className="w-full min-w-[760px] text-left text-sm">
                        <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                            <tr>
                                <th className="w-10 px-4 py-3">
                                    <input
                                        type="checkbox"
                                        checked={allChecked}
                                        onChange={(e) =>
                                            setSelectedIds(e.target.checked ? subjects.data.map((s) => s.id) : [])
                                        }
                                        className="h-4 w-4 accent-[#54A042]"
                                    />
                                </th>
                                <th className="px-4 py-3">Kode</th>
                                <th className="px-4 py-3">Nama Mata Pelajaran</th>
                                <th className="px-4 py-3">Agama</th>
                                <th className="px-4 py-3">Jurusan</th>
                                <th className="px-4 py-3">Pengoreksi Esai</th>
                                <th className="px-5 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#DCE2DA]">
                            {subjects.data.length === 0 ? (
                                <tr>
                                    <td colSpan={7} className="px-5 py-10 text-center text-xs text-[#526055]">
                                        Belum ada mata pelajaran. Klik &ldquo;Tambah Mapel&rdquo; atau import file
                                        Excel.
                                    </td>
                                </tr>
                            ) : (
                                subjects.data.map((item) => (
                                    <tr key={item.id} className="hover:bg-[#F7F8F6]">
                                        <td className="px-4 py-3">
                                            <input
                                                type="checkbox"
                                                checked={selectedIds.includes(item.id)}
                                                onChange={(e) =>
                                                    setSelectedIds((prev) =>
                                                        e.target.checked
                                                            ? [...prev, item.id]
                                                            : prev.filter((id) => id !== item.id),
                                                    )
                                                }
                                                className="h-4 w-4 accent-[#54A042]"
                                            />
                                        </td>
                                        <td className="px-4 py-3 font-mono text-xs font-semibold text-[#2E6B20]">
                                            {item.code}
                                        </td>
                                        <td className="px-4 py-3 font-medium text-[#182019]">{item.name}</td>
                                        <td className="px-4 py-3 text-xs text-[#526055]">
                                            {item.religion ? item.religion.name : 'Semua Agama'}
                                        </td>
                                        <td className="px-4 py-3">
                                            {item.all_departments ? (
                                                <StatusBadge tone="emerald">Semua Jurusan</StatusBadge>
                                            ) : (
                                                <div className="flex flex-wrap gap-1">
                                                    {item.departments.map((d) => (
                                                        <StatusBadge key={d.id} tone="neutral">
                                                            {d.code}
                                                        </StatusBadge>
                                                    ))}
                                                </div>
                                            )}
                                        </td>
                                        <td className="px-4 py-3 text-xs text-[#526055]">
                                            {item.correctors.length === 0
                                                ? '-'
                                                : item.correctors.map((c) => c.name).join(', ')}
                                        </td>
                                        <td className="px-5 py-3 text-right">
                                            <div className="inline-flex items-center gap-1.5">
                                                <button
                                                    type="button"
                                                    onClick={() => openEdit(item)}
                                                    className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                >
                                                    <Pencil className="h-3 w-3" strokeWidth={1.75} />
                                                    <span>Edit</span>
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => setDeleteTarget(item)}
                                                    className="inline-flex items-center gap-1 rounded-md border border-[#C82828] bg-white px-2.5 py-1 text-xs font-semibold text-[#C82828] hover:bg-[#FDECEC]"
                                                >
                                                    <Trash2 className="h-3 w-3" strokeWidth={1.75} />
                                                    <span>Hapus</span>
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
                <Pagination paginator={subjects} />
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={`${editing ? 'Edit' : 'Tambah'} Mata Pelajaran`}
                maxWidthClass="max-w-xl"
            >
                <form onSubmit={handleSave} className="space-y-4">
                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                        <div>
                            <label htmlFor="subj_code" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                                Kode Mapel
                            </label>
                            <input
                                id="subj_code"
                                type="text"
                                value={form.data.code}
                                onChange={(e) => form.setData('code', e.target.value)}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm uppercase focus:border-[#54A042] focus:outline-none"
                            />
                            {form.errors.code && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.code}</p>
                            )}
                        </div>
                        <div className="sm:col-span-2">
                            <label htmlFor="subj_name" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                                Nama Mata Pelajaran
                            </label>
                            <input
                                id="subj_name"
                                type="text"
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                            {form.errors.name && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.name}</p>
                            )}
                        </div>
                    </div>

                    <div>
                        <label htmlFor="subj_rel" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Filter Agama (Opsional)
                        </label>
                        <select
                            id="subj_rel"
                            value={form.data.religion_id}
                            onChange={(e) => form.setData('religion_id', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        >
                            <option value="">Berlaku untuk Semua Agama</option>
                            {religions.map((r) => (
                                <option key={r.id} value={r.id}>
                                    {r.code} — {r.name}
                                </option>
                            ))}
                        </select>
                    </div>

                    <div className="rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] p-3.5">
                        <label className="flex cursor-pointer items-center gap-2 text-xs font-semibold text-[#182019]">
                            <input
                                type="checkbox"
                                checked={form.data.all_departments}
                                onChange={(e) => form.setData('all_departments', e.target.checked)}
                                className="h-4 w-4 accent-[#54A042]"
                            />
                            <span>Berlaku untuk semua jurusan</span>
                        </label>
                        {!form.data.all_departments && (
                            <div className="mt-3 flex flex-wrap gap-2">
                                {departments.map((dept) => (
                                    <label
                                        key={dept.id}
                                        className="flex cursor-pointer items-center gap-1.5 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1.5 text-xs"
                                    >
                                        <input
                                            type="checkbox"
                                            checked={form.data.department_ids.includes(dept.id)}
                                            onChange={() => toggleInList('department_ids', dept.id)}
                                            className="accent-[#54A042]"
                                        />
                                        <span>{dept.name}</span>
                                    </label>
                                ))}
                            </div>
                        )}
                    </div>

                    <div>
                        <div className="mb-1.5 text-xs font-semibold text-[#182019]">
                            Guru Pengoreksi Esai & Argumen (Correctors)
                        </div>
                        <div className="grid max-h-40 grid-cols-1 gap-1.5 overflow-y-auto rounded-lg border border-[#DCE2DA] p-2.5 sm:grid-cols-2">
                            {teachers.map((teacher) => (
                                <label
                                    key={teacher.id}
                                    className="flex cursor-pointer items-center gap-2 rounded px-2 py-1 text-xs hover:bg-[#F7F8F6]"
                                >
                                    <input
                                        type="checkbox"
                                        checked={form.data.corrector_ids.includes(teacher.id)}
                                        onChange={() => toggleInList('corrector_ids', teacher.id)}
                                        className="accent-[#54A042]"
                                    />
                                    <span className="truncate">{teacher.name}</span>
                                </label>
                            ))}
                        </div>
                    </div>

                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-4">
                        <button
                            type="button"
                            onClick={() => setModalOpen(false)}
                            className="rounded-lg border border-[#DCE2DA] px-4 py-2 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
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
                title="Import Mata Pelajaran dari Excel"
                subtitle="Format kolom baris 2 dst: Kolom A = Kode Mapel | Kolom B = Nama Mapel | Kolom C = Kode Agama (0 = semua) | Kolom D = Kode Jurusan dipisah koma (0 = semua)."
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
                            {importForm.processing ? 'Mengimpor...' : 'Mulai Import'}
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={Boolean(deleteTarget)}
                onClose={() => setDeleteTarget(null)}
                onConfirm={confirmDelete}
                processing={processingDelete}
                title="Hapus Mata Pelajaran?"
                message={`Yakin ingin menghapus mata pelajaran "${deleteTarget?.name ?? ''}"?`}
            />

            <ConfirmDialog
                open={bulkDeleteOpen}
                onClose={() => setBulkDeleteOpen(false)}
                onConfirm={confirmBulkDelete}
                processing={processingDelete}
                title="Hapus Mata Pelajaran Terpilih?"
                message={`Sebanyak ${selectedIds.length} mata pelajaran yang dipilih akan dihapus.`}
            />
        </StaffLayout>
    );
}
