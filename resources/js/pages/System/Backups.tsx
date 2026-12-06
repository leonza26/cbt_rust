import { Head, router, useForm } from '@inertiajs/react';
import { Archive, Download, Plus, ShieldAlert, Trash2, Upload } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface SystemBackupRow {
    id: number;
    filename: string;
    app_version: string;
    backup_type: string;
    status: string;
    detail: Record<string, unknown> | null;
    creator_name: string;
    created_at: string;
    download_url: string | null;
}

interface BackupsProps {
    backups: SystemBackupRow[];
}

export default function SystemBackups({ backups }: BackupsProps) {
    const [creating, setCreating] = useState(false);
    const [confirmRestoreOpen, setConfirmRestoreOpen] = useState(false);
    const [deleteTarget, setDeleteTarget] = useState<SystemBackupRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const restoreForm = useForm<{ file: File | null }>({ file: null });

    function handleCreateBackup() {
        setCreating(true);
        router.post(
            '/system/backups',
            {},
            {
                preserveScroll: true,
                onFinish: () => setCreating(false),
            },
        );
    }

    function openRestoreConfirm(e: FormEvent) {
        e.preventDefault();
        if (!restoreForm.data.file) return;
        setConfirmRestoreOpen(true);
    }

    function executeRestore() {
        if (!restoreForm.data.file) return;
        restoreForm.post('/system/backups/restore', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                setConfirmRestoreOpen(false);
                restoreForm.reset('file');
            },
            onError: () => setConfirmRestoreOpen(false),
        });
    }

    function confirmDelete() {
        if (!deleteTarget) return;
        setDeleting(true);
        router.delete(`/system/backups/${deleteTarget.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout
            title="Backup & Restore Terenkripsi"
            actions={
                <button
                    type="button"
                    onClick={handleCreateBackup}
                    disabled={creating}
                    className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                >
                    <Plus className="h-4 w-4" strokeWidth={1.75} />
                    {creating ? 'Membuat Backup...' : 'Buat Backup (.diniyahbak)'}
                </button>
            }
        >
            <Head title="Backup & Restore — DiniyahCBT" />

            <div className="mb-5 grid grid-cols-1 gap-4 lg:grid-cols-2">
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-5">
                    <div className="flex items-start gap-3">
                        <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border border-[#CFE3C9] bg-[#EAF4E7] text-[#2E6B20]">
                            <Archive className="h-5 w-5" strokeWidth={1.75} />
                        </div>
                        <div>
                            <h2 className="text-sm font-bold text-[#182019]">Arsip Terenkripsi AES-256</h2>
                            <p className="mt-1 text-xs leading-relaxed text-[#526055]">
                                Backup menyimpan Profil Sekolah, Master Data, Peserta (beserta hash &amp; kartu
                                terenkripsi), Media, serta Bank &amp; Butir Soal ke disk privat terenkripsi menggunakan
                                kunci aplikasi
                                <code className="mx-1 rounded bg-[#EEF2ED] px-1 py-0.5 font-mono">APP_KEY</code>.
                                Unduhan dilindungi Signed URL 5 menit.
                            </p>
                        </div>
                    </div>
                </div>

                <form onSubmit={openRestoreConfirm} className="rounded-xl border border-[#DCE2DA] bg-white p-5">
                    <div className="mb-2 flex items-center gap-2 text-sm font-bold text-[#182019]">
                        <ShieldAlert className="h-4 w-4 text-[#92400E]" strokeWidth={1.75} />
                        Restore dari File `.diniyahbak`
                    </div>
                    <p className="mb-3 text-xs text-[#526055]">
                        File akan didekripsi, diverifikasi checksum SHA-256, lalu dipulihkan secara transaksional &amp;
                        idempoten.
                    </p>
                    <div className="flex flex-wrap items-center gap-2.5">
                        <input
                            type="file"
                            accept=".diniyahbak,.zip"
                            onChange={(e) => restoreForm.setData('file', e.target.files?.[0] ?? null)}
                            className="block flex-1 text-xs text-[#526055] file:mr-2 file:rounded-lg file:border file:border-[#DCE2DA] file:bg-[#F7F8F6] file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-[#182019]"
                        />
                        <button
                            type="submit"
                            disabled={!restoreForm.data.file || restoreForm.processing}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#C82828] px-4 text-xs font-semibold text-white hover:bg-[#A91F1F] disabled:opacity-50"
                        >
                            <Upload className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Restore Data
                        </button>
                    </div>
                    {restoreForm.errors.file && (
                        <div className="mt-2 rounded-lg border border-[#F8CACA] bg-[#FDECEC] px-3 py-2 text-xs text-[#961B1B]">
                            {restoreForm.errors.file}
                        </div>
                    )}
                </form>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                <div className="border-b border-[#DCE2DA] px-5 py-3.5">
                    <h2 className="text-sm font-semibold text-[#182019]">Riwayat Backup &amp; Restore</h2>
                </div>
                {backups.length === 0 ? (
                    <div className="px-5 py-12 text-center text-sm text-[#526055]">
                        Belum ada arsip backup yang tersimpan.
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-xs">
                            <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-5 py-3">Waktu &amp; Nama Berkas</th>
                                    <th className="px-4 py-3">Tipe</th>
                                    <th className="px-4 py-3">Status</th>
                                    <th className="px-4 py-3">Oleh</th>
                                    <th className="px-5 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {backups.map((b) => (
                                    <tr key={b.id} className="hover:bg-[#F7F8F6]/70">
                                        <td className="px-5 py-3.5">
                                            <div className="font-mono font-semibold text-[#182019]">{b.filename}</div>
                                            <div className="mt-0.5 font-mono text-[11px] text-[#526055]">
                                                {b.created_at} • v{b.app_version}
                                            </div>
                                        </td>
                                        <td className="px-4 py-3.5">
                                            <StatusBadge tone={b.backup_type === 'BACKUP' ? 'blue' : 'amber'}>
                                                {b.backup_type}
                                            </StatusBadge>
                                        </td>
                                        <td className="px-4 py-3.5">
                                            <StatusBadge tone={b.status === 'SUCCESS' ? 'emerald' : 'crimson'}>
                                                {b.status}
                                            </StatusBadge>
                                        </td>
                                        <td className="px-4 py-3.5 text-[#526055]">{b.creator_name}</td>
                                        <td className="px-5 py-3.5 text-right">
                                            <div className="inline-flex items-center gap-2">
                                                {b.download_url && (
                                                    <a
                                                        href={b.download_url}
                                                        className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                    >
                                                        <Download
                                                            className="h-3.5 w-3.5 text-[#54A042]"
                                                            strokeWidth={1.75}
                                                        />
                                                        Unduh (5m)
                                                    </a>
                                                )}
                                                <button
                                                    type="button"
                                                    onClick={() => setDeleteTarget(b)}
                                                    className="inline-flex h-8 items-center gap-1 rounded-lg border border-[#F8CACA] bg-[#FDECEC] px-2.5 text-xs font-semibold text-[#961B1B] hover:bg-[#F8CACA]/60"
                                                >
                                                    <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>

            <ConfirmDialog
                open={confirmRestoreOpen}
                onClose={() => setConfirmRestoreOpen(false)}
                onConfirm={executeRestore}
                title="Konfirmasi Restore Backup"
                message={`Anda akan memulihkan data dari berkas "${restoreForm.data.file?.name ?? ''}". Data master, bank soal, dan peserta dengan ID sama akan ditimpa dengan isi arsip ini. Lanjutkan?`}
                confirmLabel="Ya, Restore Sekarang"
                processing={restoreForm.processing}
            />

            <ConfirmDialog
                open={deleteTarget !== null}
                onClose={() => setDeleteTarget(null)}
                onConfirm={confirmDelete}
                title="Hapus Riwayat & Arsip Backup"
                message={`Hapus arsip "${deleteTarget?.filename ?? ''}" secara permanen dari server?`}
                confirmLabel="Hapus Arsip"
                processing={deleting}
            />
        </StaffLayout>
    );
}
