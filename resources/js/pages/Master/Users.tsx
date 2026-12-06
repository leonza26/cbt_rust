import { Head, router, useForm, usePage } from '@inertiajs/react';
import { FileSpreadsheet, KeyRound, Pencil, Plus, Power, Search, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { Pagination } from '@/components/Pagination';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator, SharedPageProps, UserRole } from '@/types';

interface StaffRow {
    id: string;
    name: string;
    email: string;
    role: UserRole;
    is_active: boolean;
}

interface UsersProps {
    users: Paginator<StaffRow>;
    filters: { search: string; role: string };
}

const ROLE_BADGE: Record<UserRole, { label: string; tone: 'emerald' | 'blue' | 'neutral' }> = {
    admin: { label: 'Admin', tone: 'emerald' },
    proktor: { label: 'Proktor', tone: 'blue' },
    guru: { label: 'Guru', tone: 'neutral' },
};

export default function Users({ users, filters }: UsersProps) {
    const { props } = usePage<SharedPageProps>();
    const [search, setSearch] = useState(filters.search);
    const [roleFilter, setRoleFilter] = useState(filters.role);
    const [selectedIds, setSelectedIds] = useState<string[]>([]);
    const [modalOpen, setModalOpen] = useState(false);
    const [editing, setEditing] = useState<StaffRow | null>(null);
    const [resetTarget, setResetTarget] = useState<StaffRow | null>(null);
    const [importOpen, setImportOpen] = useState(false);
    const [deleteTarget, setDeleteTarget] = useState<StaffRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const form = useForm<{ name: string; email: string; password: string; role: UserRole }>({
        name: '',
        email: '',
        password: '',
        role: 'guru',
    });

    const resetForm = useForm({ password: '' });
    const importForm = useForm<{ file: File | null }>({ file: null });

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get('/users', { search, role: roleFilter }, { preserveState: true, replace: true });
    }

    function openCreate() {
        setEditing(null);
        form.setData({ name: '', email: '', password: '', role: 'guru' });
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(item: StaffRow) {
        setEditing(item);
        form.setData({ name: item.name, email: item.email, password: '', role: item.role });
        form.clearErrors();
        setModalOpen(true);
    }

    function handleSave(event: FormEvent) {
        event.preventDefault();
        if (editing) {
            form.put(`/users/${editing.id}`, {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        } else {
            form.post('/users', {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        }
    }

    function handleResetPassword(event: FormEvent) {
        event.preventDefault();
        if (!resetTarget) return;
        resetForm.post(`/users/${resetTarget.id}/reset-password`, {
            preserveScroll: true,
            onSuccess: () => {
                setResetTarget(null);
                resetForm.reset();
            },
        });
    }

    function handleImport(event: FormEvent) {
        event.preventDefault();
        importForm.post('/users/import', {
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
        setDeleting(true);
        router.delete(`/users/${deleteTarget.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout
            title="Manajemen Akun Staf"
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
                        <span>Tambah Staf</span>
                    </button>
                </div>
            }
        >
            <Head title="Akun Staf — DiniyahCBT" />

            <div className="rounded-xl border border-[#DCE2DA] bg-white">
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#DCE2DA] px-5 py-4">
                    <form onSubmit={applyFilter} className="flex flex-wrap items-center gap-2">
                        <div className="relative w-64">
                            <Search
                                className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]"
                                strokeWidth={1.75}
                            />
                            <input
                                type="text"
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                placeholder="Cari nama atau email..."
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] pr-3 pl-9 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                        </div>
                        <select
                            value={roleFilter}
                            onChange={(e) => setRoleFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-3 text-xs font-medium"
                        >
                            <option value="">Semua Peran</option>
                            <option value="admin">Admin</option>
                            <option value="proktor">Proktor</option>
                            <option value="guru">Guru</option>
                        </select>
                        <button
                            type="submit"
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                        >
                            Terapkan
                        </button>
                    </form>

                    {selectedIds.length > 0 && (
                        <button
                            type="button"
                            onClick={() =>
                                router.post(
                                    '/users/bulk-delete',
                                    { ids: selectedIds },
                                    { preserveScroll: true, onSuccess: () => setSelectedIds([]) },
                                )
                            }
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#C82828] bg-[#FDECEC] px-3 text-xs font-semibold text-[#961B1B]"
                        >
                            <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                            <span>Hapus {selectedIds.length} Terpilih</span>
                        </button>
                    )}
                </div>

                <div className="overflow-x-auto">
                    <table className="w-full min-w-[740px] text-left text-sm">
                        <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                            <tr>
                                <th className="w-10 px-4 py-3" />
                                <th className="px-4 py-3">Nama Staf</th>
                                <th className="px-4 py-3">Email</th>
                                <th className="px-4 py-3">Peran</th>
                                <th className="px-4 py-3">Status</th>
                                <th className="px-5 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#DCE2DA]">
                            {users.data.map((u) => {
                                const isSelf = u.id === props.authUser?.id;
                                const badge = ROLE_BADGE[u.role];
                                return (
                                    <tr key={u.id} className="hover:bg-[#F7F8F6]">
                                        <td className="px-4 py-3">
                                            {!isSelf && (
                                                <input
                                                    type="checkbox"
                                                    checked={selectedIds.includes(u.id)}
                                                    onChange={(e) =>
                                                        setSelectedIds((prev) =>
                                                            e.target.checked
                                                                ? [...prev, u.id]
                                                                : prev.filter((id) => id !== u.id),
                                                        )
                                                    }
                                                    className="h-4 w-4 accent-[#54A042]"
                                                />
                                            )}
                                        </td>
                                        <td className="px-4 py-3 font-medium text-[#182019]">
                                            {u.name}
                                            {isSelf && <span className="ml-2 text-xs text-[#2E6B20]">(Anda)</span>}
                                        </td>
                                        <td className="px-4 py-3 font-mono text-xs text-[#526055]">{u.email}</td>
                                        <td className="px-4 py-3">
                                            <StatusBadge tone={badge.tone}>{badge.label}</StatusBadge>
                                        </td>
                                        <td className="px-4 py-3">
                                            <StatusBadge tone={u.is_active ? 'emerald' : 'crimson'}>
                                                {u.is_active ? 'Aktif' : 'Nonaktif'}
                                            </StatusBadge>
                                        </td>
                                        <td className="px-5 py-3 text-right">
                                            <div className="inline-flex items-center gap-1.5">
                                                <button
                                                    type="button"
                                                    onClick={() => openEdit(u)}
                                                    className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold hover:bg-[#EEF2ED]"
                                                >
                                                    <Pencil className="h-3 w-3" strokeWidth={1.75} />
                                                    <span>Edit</span>
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => setResetTarget(u)}
                                                    className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold hover:bg-[#EEF2ED]"
                                                >
                                                    <KeyRound className="h-3 w-3" strokeWidth={1.75} />
                                                    <span>Reset Sandi</span>
                                                </button>
                                                {!isSelf && (
                                                    <>
                                                        <button
                                                            type="button"
                                                            onClick={() =>
                                                                router.post(
                                                                    `/users/${u.id}/toggle-active`,
                                                                    {},
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                            className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold hover:bg-[#EEF2ED]"
                                                        >
                                                            <Power className="h-3 w-3" strokeWidth={1.75} />
                                                            <span>{u.is_active ? 'Nonaktifkan' : 'Aktifkan'}</span>
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => setDeleteTarget(u)}
                                                            className="inline-flex items-center gap-1 rounded-md border border-[#C82828] bg-white px-2.5 py-1 text-xs font-semibold text-[#C82828] hover:bg-[#FDECEC]"
                                                        >
                                                            <Trash2 className="h-3 w-3" strokeWidth={1.75} />
                                                            <span>Hapus</span>
                                                        </button>
                                                    </>
                                                )}
                                            </div>
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
                <Pagination paginator={users} />
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={`${editing ? 'Edit' : 'Tambah'} Akun Staf`}
            >
                <form onSubmit={handleSave} className="space-y-4">
                    <div>
                        <label htmlFor="st_name" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Nama Lengkap
                        </label>
                        <input
                            id="st_name"
                            type="text"
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {form.errors.name && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.name}</p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="st_email" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Email
                        </label>
                        <input
                            id="st_email"
                            type="email"
                            value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {form.errors.email && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.email}</p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="st_role" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Peran Sistem
                        </label>
                        <select
                            id="st_role"
                            value={form.data.role}
                            onChange={(e) => form.setData('role', e.target.value as UserRole)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        >
                            <option value="admin">Administrator</option>
                            <option value="proktor">Proktor Ruangan</option>
                            <option value="guru">Guru Mapel</option>
                        </select>
                        {form.errors.role && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.role}</p>
                        )}
                    </div>
                    {!editing && (
                        <div>
                            <label htmlFor="st_pw" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                                Kata Sandi Awal (min. 6 karakter)
                            </label>
                            <input
                                id="st_pw"
                                type="password"
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                            {form.errors.password && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.password}</p>
                            )}
                        </div>
                    )}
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
                open={Boolean(resetTarget)}
                onClose={() => setResetTarget(null)}
                title={`Reset Sandi — ${resetTarget?.name ?? ''}`}
            >
                <form onSubmit={handleResetPassword} className="space-y-4">
                    <div>
                        <label htmlFor="rst_pw" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Kata Sandi Baru (min. 6 karakter)
                        </label>
                        <input
                            id="rst_pw"
                            type="password"
                            value={resetForm.data.password}
                            onChange={(e) => resetForm.setData('password', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {resetForm.errors.password && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{resetForm.errors.password}</p>
                        )}
                    </div>
                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-4">
                        <button
                            type="button"
                            onClick={() => setResetTarget(null)}
                            className="rounded-lg border border-[#DCE2DA] px-4 py-2 text-xs font-semibold text-[#182019]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={resetForm.processing}
                            className="rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            Simpan Sandi Baru
                        </button>
                    </div>
                </form>
            </Modal>

            <Modal
                open={importOpen}
                onClose={() => setImportOpen(false)}
                title="Import Akun Staf dari Excel"
                subtitle="Kolom A = Nama | Kolom B = Email | Kolom C = Kata Sandi | Kolom D = Peran (admin/proktor/guru)."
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
                processing={deleting}
                title="Hapus Akun Staf?"
                message={`Akun "${deleteTarget?.name ?? ''}" (${deleteTarget?.email ?? ''}) akan dinonaktifkan dan dihapus.`}
            />
        </StaffLayout>
    );
}
