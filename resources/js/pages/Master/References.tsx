import { Head, router, useForm } from '@inertiajs/react';
import { Pencil, Plus, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { StaffLayout } from '@/layouts/StaffLayout';

interface ReferenceItem {
    id: string;
    code: string;
    name: string;
}

interface ReferencesProps {
    religions: ReferenceItem[];
    departments: ReferenceItem[];
}

export default function References({ religions, departments }: ReferencesProps) {
    const [kind, setKind] = useState<'religion' | 'department'>('religion');
    const [editing, setEditing] = useState<ReferenceItem | null>(null);
    const [modalOpen, setModalOpen] = useState(false);
    const [deleteTarget, setDeleteTarget] = useState<{
        kind: 'religion' | 'department';
        item: ReferenceItem;
    } | null>(null);
    const [deleting, setDeleting] = useState(false);

    const form = useForm({
        code: '',
        name: '',
    });

    function openCreate(nextKind: 'religion' | 'department') {
        setKind(nextKind);
        setEditing(null);
        form.reset();
        form.clearErrors();
        setModalOpen(true);
    }

    function openEdit(nextKind: 'religion' | 'department', item: ReferenceItem) {
        setKind(nextKind);
        setEditing(item);
        form.setData({ code: item.code, name: item.name });
        form.clearErrors();
        setModalOpen(true);
    }

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        const base = kind === 'religion' ? '/religions' : '/departments';
        if (editing) {
            form.put(`${base}/${editing.id}`, {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        } else {
            form.post(base, {
                preserveScroll: true,
                onSuccess: () => setModalOpen(false),
            });
        }
    }

    function confirmDelete() {
        if (!deleteTarget) return;
        setDeleting(true);
        const base = deleteTarget.kind === 'religion' ? '/religions' : '/departments';
        router.delete(`${base}/${deleteTarget.item.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout title="Master Agama & Jurusan">
            <Head title="Agama & Jurusan — DiniyahCBT" />

            <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
                <section className="rounded-xl border border-[#DCE2DA] bg-white">
                    <div className="flex items-center justify-between border-b border-[#DCE2DA] px-5 py-4">
                        <div>
                            <h2 className="text-base font-semibold text-[#182019]">Data Agama</h2>
                            <p className="mt-0.5 text-xs text-[#526055]">
                                Referensi agama untuk pemetaan peserta dan mapel keagamaan.
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => openCreate('religion')}
                            className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg bg-[#54A042] px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                        >
                            <Plus className="h-3.5 w-3.5" strokeWidth={1.75} />
                            <span>Tambah</span>
                        </button>
                    </div>

                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-5 py-3">Kode</th>
                                    <th className="px-4 py-3">Nama Agama</th>
                                    <th className="px-5 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {religions.length === 0 ? (
                                    <tr>
                                        <td colSpan={3} className="px-5 py-8 text-center text-xs text-[#526055]">
                                            Belum ada data agama.
                                        </td>
                                    </tr>
                                ) : (
                                    religions.map((item) => (
                                        <tr key={item.id} className="hover:bg-[#F7F8F6]">
                                            <td className="px-5 py-3 font-mono text-xs font-semibold text-[#2E6B20]">
                                                {item.code}
                                            </td>
                                            <td className="px-4 py-3 font-medium text-[#182019]">{item.name}</td>
                                            <td className="px-5 py-3 text-right">
                                                <div className="inline-flex items-center gap-1.5">
                                                    <button
                                                        type="button"
                                                        onClick={() => openEdit('religion', item)}
                                                        className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                    >
                                                        <Pencil className="h-3 w-3" strokeWidth={1.75} />
                                                        <span>Edit</span>
                                                    </button>
                                                    <button
                                                        type="button"
                                                        onClick={() => setDeleteTarget({ kind: 'religion', item })}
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
                </section>

                <section className="rounded-xl border border-[#DCE2DA] bg-white">
                    <div className="flex items-center justify-between border-b border-[#DCE2DA] px-5 py-4">
                        <div>
                            <h2 className="text-base font-semibold text-[#182019]">Data Jurusan / Peminatan</h2>
                            <p className="mt-0.5 text-xs text-[#526055]">
                                Referensi jurusan untuk penargetan peserta & bank soal.
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => openCreate('department')}
                            className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg bg-[#54A042] px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                        >
                            <Plus className="h-3.5 w-3.5" strokeWidth={1.75} />
                            <span>Tambah</span>
                        </button>
                    </div>

                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-5 py-3">Kode</th>
                                    <th className="px-4 py-3">Nama Jurusan</th>
                                    <th className="px-5 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {departments.length === 0 ? (
                                    <tr>
                                        <td colSpan={3} className="px-5 py-8 text-center text-xs text-[#526055]">
                                            Belum ada data jurusan.
                                        </td>
                                    </tr>
                                ) : (
                                    departments.map((item) => (
                                        <tr key={item.id} className="hover:bg-[#F7F8F6]">
                                            <td className="px-5 py-3 font-mono text-xs font-semibold text-[#2E6B20]">
                                                {item.code}
                                            </td>
                                            <td className="px-4 py-3 font-medium text-[#182019]">{item.name}</td>
                                            <td className="px-5 py-3 text-right">
                                                <div className="inline-flex items-center gap-1.5">
                                                    <button
                                                        type="button"
                                                        onClick={() => openEdit('department', item)}
                                                        className="inline-flex items-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                    >
                                                        <Pencil className="h-3 w-3" strokeWidth={1.75} />
                                                        <span>Edit</span>
                                                    </button>
                                                    <button
                                                        type="button"
                                                        onClick={() => setDeleteTarget({ kind: 'department', item })}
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
                </section>
            </div>

            <Modal
                open={modalOpen}
                onClose={() => setModalOpen(false)}
                title={`${editing ? 'Edit' : 'Tambah'} ${kind === 'religion' ? 'Agama' : 'Jurusan'}`}
            >
                <form onSubmit={handleSubmit} className="space-y-4">
                    <div>
                        <label htmlFor="ref_code" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Kode
                        </label>
                        <input
                            id="ref_code"
                            type="text"
                            value={form.data.code}
                            onChange={(e) => form.setData('code', e.target.value)}
                            placeholder={kind === 'religion' ? 'Contoh: ISL' : 'Contoh: IPA'}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm uppercase focus:border-[#54A042] focus:outline-none"
                        />
                        {form.errors.code && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.code}</p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="ref_name" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Nama
                        </label>
                        <input
                            id="ref_name"
                            type="text"
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {form.errors.name && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{form.errors.name}</p>
                        )}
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

            <ConfirmDialog
                open={Boolean(deleteTarget)}
                onClose={() => setDeleteTarget(null)}
                onConfirm={confirmDelete}
                processing={deleting}
                title={`Hapus ${deleteTarget?.kind === 'religion' ? 'Agama' : 'Jurusan'}?`}
                message={`Anda yakin ingin menghapus "${deleteTarget?.item.name ?? ''}"? Data tidak dapat dihapus jika masih dipakai oleh peserta aktif.`}
            />
        </StaffLayout>
    );
}
