import { Head, Link, router, useForm } from '@inertiajs/react';
import { FileSpreadsheet, FolderTree, Pencil, Plus, Trash2, UserPlus } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface GroupSummary {
    id: string;
    parent_id: string | null;
    name: string;
    member_count: number;
}

interface MemberItem {
    id: string;
    student_id: string;
    exam_number: string;
    name: string;
    session_number: number;
}

interface StudentPicker {
    id: string;
    exam_number: string;
    name: string;
    session_number: number;
}

interface GroupsProps {
    groups: GroupSummary[];
    selectedGroupId: string | null;
    members: MemberItem[];
    availableStudents: StudentPicker[];
    canManage: boolean;
}

export default function Groups({ groups, selectedGroupId, members, availableStudents, canManage }: GroupsProps) {
    const [groupModalOpen, setGroupModalOpen] = useState(false);
    const [editingGroup, setEditingGroup] = useState<GroupSummary | null>(null);
    const [addMemberOpen, setAddMemberOpen] = useState(false);
    const [importOpen, setImportOpen] = useState(false);
    const [deleteGroup, setDeleteGroup] = useState<GroupSummary | null>(null);
    const [studentSearch, setStudentSearch] = useState('');
    const [pickedStudents, setPickedStudents] = useState<string[]>([]);
    const [deleting, setDeleting] = useState(false);

    const groupForm = useForm({ name: '', parent_id: '' });
    const importForm = useForm<{ file: File | null }>({ file: null });

    const selectedGroup = groups.find((g) => g.id === selectedGroupId) ?? null;

    function openCreateGroup() {
        setEditingGroup(null);
        groupForm.setData({ name: '', parent_id: '' });
        groupForm.clearErrors();
        setGroupModalOpen(true);
    }

    function openEditGroup(group: GroupSummary) {
        setEditingGroup(group);
        groupForm.setData({ name: group.name, parent_id: group.parent_id ?? '' });
        groupForm.clearErrors();
        setGroupModalOpen(true);
    }

    function handleSaveGroup(event: FormEvent) {
        event.preventDefault();
        groupForm.transform((data) => ({
            name: data.name,
            parent_id: data.parent_id || null,
        }));
        if (editingGroup) {
            groupForm.put(`/groups/${editingGroup.id}`, {
                preserveScroll: true,
                onSuccess: () => setGroupModalOpen(false),
            });
        } else {
            groupForm.post('/groups', {
                onSuccess: () => setGroupModalOpen(false),
            });
        }
    }

    function handleAddMembers(event: FormEvent) {
        event.preventDefault();
        if (!selectedGroup || pickedStudents.length === 0) return;
        router.post(
            `/groups/${selectedGroup.id}/members`,
            { student_ids: pickedStudents },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setAddMemberOpen(false);
                    setPickedStudents([]);
                },
            },
        );
    }

    function handleImportMembers(event: FormEvent) {
        event.preventDefault();
        if (!selectedGroup) return;
        importForm.post(`/groups/${selectedGroup.id}/members/import`, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                setImportOpen(false);
                importForm.reset();
            },
        });
    }

    function confirmDeleteGroup() {
        if (!deleteGroup) return;
        setDeleting(true);
        router.delete(`/groups/${deleteGroup.id}`, {
            onFinish: () => {
                setDeleting(false);
                setDeleteGroup(null);
            },
        });
    }

    const filteredAvailable = availableStudents.filter((s) => {
        const q = studentSearch.trim().toLowerCase();
        if (!q) return true;
        return s.name.toLowerCase().includes(q) || s.exam_number.toLowerCase().includes(q);
    });

    return (
        <StaffLayout
            title="Master Kelas & Grup Peserta"
            actions={
                canManage ? (
                    <button
                        type="button"
                        onClick={openCreateGroup}
                        className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                    >
                        <Plus className="h-3.5 w-3.5" strokeWidth={1.75} />
                        <span>Tambah Grup</span>
                    </button>
                ) : null
            }
        >
            <Head title="Kelas & Grup — DiniyahCBT" />

            <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
                <section className="rounded-xl border border-[#DCE2DA] bg-white lg:col-span-4">
                    <div className="flex items-center gap-2 border-b border-[#DCE2DA] px-5 py-4">
                        <FolderTree className="h-4 w-4 text-[#54A042]" strokeWidth={1.75} />
                        <h2 className="text-base font-semibold text-[#182019]">Daftar Kelas / Grup</h2>
                    </div>

                    {groups.length === 0 ? (
                        <div className="px-5 py-10 text-center text-xs text-[#526055]">
                            Belum ada kelas atau grup terdaftar.
                        </div>
                    ) : (
                        <ul className="divide-y divide-[#DCE2DA]">
                            {groups.map((group) => {
                                const parent = groups.find((p) => p.id === group.parent_id);
                                const isSelected = group.id === selectedGroupId;

                                return (
                                    <li
                                        key={group.id}
                                        className={`flex items-center justify-between gap-2 px-4 py-3 ${
                                            isSelected ? 'bg-[#EAF4E7]' : 'hover:bg-[#F7F8F6]'
                                        }`}
                                    >
                                        <Link href={`/groups?group=${group.id}`} className="min-w-0 flex-1">
                                            <div className="truncate text-sm font-semibold text-[#182019]">
                                                {group.name}
                                            </div>
                                            <div className="mt-0.5 text-xs text-[#526055]">
                                                {parent ? `Induk: ${parent.name} • ` : ''}
                                                <span className="font-mono tabular-nums">
                                                    {group.member_count} anggota
                                                </span>
                                            </div>
                                        </Link>

                                        {canManage && (
                                            <div className="flex shrink-0 items-center gap-1">
                                                <button
                                                    type="button"
                                                    onClick={() => openEditGroup(group)}
                                                    aria-label={`Edit ${group.name}`}
                                                    className="rounded p-1.5 text-[#526055] hover:bg-white hover:text-[#182019]"
                                                >
                                                    <Pencil className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => setDeleteGroup(group)}
                                                    aria-label={`Hapus ${group.name}`}
                                                    className="rounded p-1.5 text-[#C82828] hover:bg-[#FDECEC]"
                                                >
                                                    <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                </button>
                                            </div>
                                        )}
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                </section>

                <section className="rounded-xl border border-[#DCE2DA] bg-white lg:col-span-8">
                    <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#DCE2DA] px-5 py-4">
                        <div>
                            <h2 className="text-base font-semibold text-[#182019]">
                                {selectedGroup ? `Anggota Grup: ${selectedGroup.name}` : 'Pilih Grup'}
                            </h2>
                            <p className="mt-0.5 text-xs text-[#526055]">
                                {selectedGroup
                                    ? `${members.length} peserta aktif dalam grup ini.`
                                    : 'Pilih salah satu grup di sebelah kiri untuk melihat anggota.'}
                            </p>
                        </div>

                        {canManage && selectedGroup && (
                            <div className="flex flex-wrap items-center gap-2">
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
                                    onClick={() => setAddMemberOpen(true)}
                                    className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                >
                                    <UserPlus className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    <span>Tambah Anggota</span>
                                </button>
                            </div>
                        )}
                    </div>

                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-5 py-3">Nomor Ujian</th>
                                    <th className="px-4 py-3">Nama Peserta</th>
                                    <th className="px-4 py-3">Sesi</th>
                                    {canManage && <th className="px-5 py-3 text-right">Aksi</th>}
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {members.length === 0 ? (
                                    <tr>
                                        <td
                                            colSpan={canManage ? 4 : 3}
                                            className="px-5 py-10 text-center text-xs text-[#526055]"
                                        >
                                            Belum ada peserta di grup ini.
                                        </td>
                                    </tr>
                                ) : (
                                    members.map((m) => (
                                        <tr key={m.id} className="hover:bg-[#F7F8F6]">
                                            <td className="px-5 py-3 font-mono text-xs font-semibold text-[#182019]">
                                                {m.exam_number}
                                            </td>
                                            <td className="px-4 py-3 font-medium text-[#182019]">{m.name}</td>
                                            <td className="px-4 py-3">
                                                <StatusBadge tone="neutral">Sesi {m.session_number}</StatusBadge>
                                            </td>
                                            {canManage && selectedGroup && (
                                                <td className="px-5 py-3 text-right">
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            router.delete(
                                                                `/groups/${selectedGroup.id}/members/${m.student_id}`,
                                                                { preserveScroll: true },
                                                            )
                                                        }
                                                        className="inline-flex items-center gap-1 rounded-md border border-[#C82828] px-2.5 py-1 text-xs font-semibold text-[#C82828] hover:bg-[#FDECEC]"
                                                    >
                                                        Keluarkan
                                                    </button>
                                                </td>
                                            )}
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            </div>

            <Modal
                open={groupModalOpen}
                onClose={() => setGroupModalOpen(false)}
                title={`${editingGroup ? 'Edit' : 'Tambah'} Kelas / Grup`}
            >
                <form onSubmit={handleSaveGroup} className="space-y-4">
                    <div>
                        <label htmlFor="grp_name" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Nama Kelas / Grup
                        </label>
                        <input
                            id="grp_name"
                            type="text"
                            value={groupForm.data.name}
                            onChange={(e) => groupForm.setData('name', e.target.value)}
                            placeholder="Contoh: XII IPA 1"
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {groupForm.errors.name && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{groupForm.errors.name}</p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="grp_parent" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Grup Induk (Opsional)
                        </label>
                        <select
                            id="grp_parent"
                            value={groupForm.data.parent_id}
                            onChange={(e) => groupForm.setData('parent_id', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        >
                            <option value="">Tanpa Induk (Tingkat Atas)</option>
                            {groups
                                .filter((g) => g.id !== editingGroup?.id)
                                .map((g) => (
                                    <option key={g.id} value={g.id}>
                                        {g.name}
                                    </option>
                                ))}
                        </select>
                        {groupForm.errors.parent_id && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{groupForm.errors.parent_id}</p>
                        )}
                    </div>
                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-4">
                        <button
                            type="button"
                            onClick={() => setGroupModalOpen(false)}
                            className="rounded-lg border border-[#DCE2DA] px-4 py-2 text-xs font-semibold text-[#182019]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={groupForm.processing}
                            className="rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            {groupForm.processing ? 'Menyimpan...' : 'Simpan'}
                        </button>
                    </div>
                </form>
            </Modal>

            <Modal
                open={addMemberOpen}
                onClose={() => setAddMemberOpen(false)}
                title={`Tambah Anggota ke ${selectedGroup?.name ?? ''}`}
                maxWidthClass="max-w-xl"
            >
                <form onSubmit={handleAddMembers} className="space-y-4">
                    <input
                        type="text"
                        value={studentSearch}
                        onChange={(e) => setStudentSearch(e.target.value)}
                        placeholder="Cari nomor ujian atau nama peserta..."
                        className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                    />
                    <div className="max-h-64 divide-y divide-[#DCE2DA] overflow-y-auto rounded-lg border border-[#DCE2DA]">
                        {filteredAvailable.length === 0 ? (
                            <div className="p-4 text-center text-xs text-[#526055]">
                                Tidak ada peserta tersedia untuk ditambahkan.
                            </div>
                        ) : (
                            filteredAvailable.map((s) => (
                                <label
                                    key={s.id}
                                    className="flex cursor-pointer items-center justify-between gap-3 px-3 py-2 text-xs hover:bg-[#F7F8F6]"
                                >
                                    <div className="flex items-center gap-2.5">
                                        <input
                                            type="checkbox"
                                            checked={pickedStudents.includes(s.id)}
                                            onChange={(e) =>
                                                setPickedStudents((prev) =>
                                                    e.target.checked
                                                        ? [...prev, s.id]
                                                        : prev.filter((id) => id !== s.id),
                                                )
                                            }
                                            className="accent-[#54A042]"
                                        />
                                        <span className="font-mono font-semibold text-[#182019]">{s.exam_number}</span>
                                        <span>{s.name}</span>
                                    </div>
                                    <span className="text-[#526055]">Sesi {s.session_number}</span>
                                </label>
                            ))
                        )}
                    </div>
                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-4">
                        <button
                            type="button"
                            onClick={() => setAddMemberOpen(false)}
                            className="rounded-lg border border-[#DCE2DA] px-4 py-2 text-xs font-semibold text-[#182019]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={pickedStudents.length === 0}
                            className="rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            Masukkan {pickedStudents.length} Peserta
                        </button>
                    </div>
                </form>
            </Modal>

            <Modal
                open={importOpen}
                onClose={() => setImportOpen(false)}
                title="Import Anggota Grup dari Excel"
                subtitle="Masukkan Nomor Ujian pada Kolom B (atau Kolom A jika hanya 1 kolom) mulai baris 2."
            >
                <form onSubmit={handleImportMembers} className="space-y-4">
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
                            Import Sekarang
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={Boolean(deleteGroup)}
                onClose={() => setDeleteGroup(null)}
                onConfirm={confirmDeleteGroup}
                processing={deleting}
                title="Hapus Kelas / Grup?"
                message={`Grup "${deleteGroup?.name ?? ''}" dan daftar keanggotaannya akan dihapus.`}
            />
        </StaffLayout>
    );
}
