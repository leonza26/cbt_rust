import { Head, Link, router, useForm } from '@inertiajs/react';
import { Copy, Folder, FolderPlus, Music, Trash2, Upload } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface MediaDirectoryItem {
    id: string;
    name: string;
    slug: string;
}

interface MediaFileItem {
    id: string;
    directory_id: string;
    filename: string;
    relative_path: string;
    url: string;
    mime_type: string;
    extension: string;
    size_bytes: number;
    is_image: boolean;
    is_audio: boolean;
}

interface MediaManagerProps {
    directories: MediaDirectoryItem[];
    selectedDirectoryId: string | null;
    files: MediaFileItem[];
}

export default function MediaManager({ directories, selectedDirectoryId, files }: MediaManagerProps) {
    const [dirModalOpen, setDirModalOpen] = useState(false);
    const [deleteDir, setDeleteDir] = useState<MediaDirectoryItem | null>(null);
    const [deleteFile, setDeleteFile] = useState<MediaFileItem | null>(null);
    const [copiedId, setCopiedId] = useState<string | null>(null);
    const [deleting, setDeleting] = useState(false);

    const dirForm = useForm({ name: '' });
    const uploadForm = useForm<{ directory_id: string; file: File | null }>({
        directory_id: selectedDirectoryId ?? '',
        file: null,
    });

    const selectedDirectory = directories.find((d) => d.id === selectedDirectoryId) ?? null;

    function handleCreateDir(event: FormEvent) {
        event.preventDefault();
        dirForm.post('/media/directories', {
            onSuccess: () => {
                setDirModalOpen(false);
                dirForm.reset();
            },
        });
    }

    function handleUpload(event: FormEvent) {
        event.preventDefault();
        if (!selectedDirectoryId) return;
        uploadForm.transform((data) => ({
            directory_id: selectedDirectoryId,
            file: data.file,
        }));
        uploadForm.post('/media/files', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => uploadForm.setData('file', null),
        });
    }

    function copyUrl(file: MediaFileItem) {
        void navigator.clipboard?.writeText(file.url);
        setCopiedId(file.id);
        setTimeout(() => setCopiedId((prev) => (prev === file.id ? null : prev)), 1800);
    }

    function confirmDeleteDirectory() {
        if (!deleteDir) return;
        setDeleting(true);
        router.delete(`/media/directories/${deleteDir.id}`, {
            onFinish: () => {
                setDeleting(false);
                setDeleteDir(null);
            },
        });
    }

    function confirmDeleteFile() {
        if (!deleteFile) return;
        setDeleting(true);
        router.delete(`/media/files/${deleteFile.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeleteFile(null);
            },
        });
    }

    return (
        <StaffLayout
            title="Media Manager (WebP & Audio Listening)"
            actions={
                <button
                    type="button"
                    onClick={() => setDirModalOpen(true)}
                    className="inline-flex min-h-[36px] items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                >
                    <FolderPlus className="h-3.5 w-3.5" strokeWidth={1.75} />
                    <span>Folder Baru</span>
                </button>
            }
        >
            <Head title="Media Manager — DiniyahCBT" />

            <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
                <section className="rounded-xl border border-[#DCE2DA] bg-white lg:col-span-4">
                    <div className="border-b border-[#DCE2DA] px-5 py-4">
                        <h2 className="text-base font-semibold text-[#182019]">Direktori Media</h2>
                        <p className="mt-0.5 text-xs text-[#526055]">
                            Gambar otomatis dikonversi ke WebP ringan tanpa hardcode IP server.
                        </p>
                    </div>
                    {directories.length === 0 ? (
                        <div className="px-5 py-8 text-center text-xs text-[#526055]">
                            Belum ada direktori media. Buat folder baru untuk mulai mengunggah gambar atau audio.
                        </div>
                    ) : (
                        <ul className="divide-y divide-[#DCE2DA]">
                            {directories.map((dir) => (
                                <li
                                    key={dir.id}
                                    className={`flex items-center justify-between gap-2 px-4 py-3 ${
                                        dir.id === selectedDirectoryId ? 'bg-[#EAF4E7]' : 'hover:bg-[#F7F8F6]'
                                    }`}
                                >
                                    <Link
                                        href={`/media?directory=${dir.id}`}
                                        className="flex min-w-0 flex-1 items-center gap-2.5"
                                    >
                                        <Folder className="h-4 w-4 shrink-0 text-[#54A042]" strokeWidth={1.75} />
                                        <div className="min-w-0">
                                            <div className="truncate text-sm font-semibold text-[#182019]">
                                                {dir.name}
                                            </div>
                                            <div className="truncate font-mono text-[11px] text-[#526055]">
                                                /media/{dir.slug}
                                            </div>
                                        </div>
                                    </Link>
                                    <button
                                        type="button"
                                        onClick={() => setDeleteDir(dir)}
                                        aria-label={`Hapus direktori ${dir.name}`}
                                        className="rounded p-1.5 text-[#C82828] hover:bg-[#FDECEC]"
                                    >
                                        <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <section className="rounded-xl border border-[#DCE2DA] bg-white lg:col-span-8">
                    <div className="border-b border-[#DCE2DA] px-5 py-4">
                        <div className="flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <h2 className="text-base font-semibold text-[#182019]">
                                    {selectedDirectory ? `Isi Direktori: ${selectedDirectory.name}` : 'Pilih Direktori'}
                                </h2>
                                <p className="mt-0.5 text-xs text-[#526055]">
                                    Mendukung gambar PNG/JPG/GIF/WebP (otomatis WebP) & audio MP3/WAV/OGG/M4A.
                                </p>
                            </div>
                        </div>

                        {selectedDirectory && (
                            <form onSubmit={handleUpload} className="mt-4 flex flex-wrap items-center gap-2">
                                <input
                                    type="file"
                                    accept="image/*,audio/mpeg,audio/wav,audio/ogg,audio/mp4"
                                    onChange={(e) => uploadForm.setData('file', e.target.files?.[0] ?? null)}
                                    className="flex-1 rounded-lg border border-[#DCE2DA] px-2.5 py-1.5 text-xs"
                                />
                                <button
                                    type="submit"
                                    disabled={uploadForm.processing || !uploadForm.data.file}
                                    className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                                >
                                    <Upload className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    <span>{uploadForm.processing ? 'Mengunggah...' : 'Unggah Media'}</span>
                                </button>
                                {uploadForm.errors.file && (
                                    <p className="w-full text-xs font-medium text-[#C82828]">
                                        {uploadForm.errors.file}
                                    </p>
                                )}
                            </form>
                        )}
                    </div>

                    {files.length === 0 ? (
                        <div className="px-5 py-12 text-center text-xs text-[#526055]">
                            Belum ada file media pada direktori ini.
                        </div>
                    ) : (
                        <div className="grid grid-cols-1 gap-4 p-5 sm:grid-cols-2 lg:grid-cols-3">
                            {files.map((file) => (
                                <div
                                    key={file.id}
                                    className="flex flex-col overflow-hidden rounded-lg border border-[#DCE2DA] bg-[#F7F8F6]"
                                >
                                    <div className="flex h-36 items-center justify-center bg-white p-2">
                                        {file.is_image ? (
                                            <img
                                                src={file.url}
                                                alt={file.filename}
                                                className="max-h-full max-w-full object-contain"
                                            />
                                        ) : (
                                            <div className="w-full px-2 text-center">
                                                <Music className="mx-auto h-7 w-7 text-[#54A042]" strokeWidth={1.75} />
                                                <audio controls src={file.url} className="mt-2 w-full" />
                                            </div>
                                        )}
                                    </div>
                                    <div className="flex flex-1 flex-col justify-between border-t border-[#DCE2DA] p-3">
                                        <div>
                                            <div className="truncate font-mono text-xs font-semibold text-[#182019]">
                                                {file.filename}
                                            </div>
                                            <div className="mt-1 flex items-center justify-between text-[11px] text-[#526055]">
                                                <StatusBadge tone="neutral">{file.extension.toUpperCase()}</StatusBadge>
                                                <span className="font-mono tabular-nums">
                                                    {Math.max(1, Math.round(file.size_bytes / 1024))} KB
                                                </span>
                                            </div>
                                        </div>

                                        <div className="mt-3 flex items-center gap-1.5">
                                            <button
                                                type="button"
                                                onClick={() => copyUrl(file)}
                                                className="inline-flex flex-1 items-center justify-center gap-1 rounded-md border border-[#DCE2DA] bg-white px-2.5 py-1 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                            >
                                                <Copy className="h-3 w-3" strokeWidth={1.75} />
                                                <span>{copiedId === file.id ? 'Tersalin' : 'Salin URL'}</span>
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => setDeleteFile(file)}
                                                className="rounded-md border border-[#C82828] bg-white p-1.5 text-[#C82828] hover:bg-[#FDECEC]"
                                            >
                                                <Trash2 className="h-3 w-3" strokeWidth={1.75} />
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </section>
            </div>

            <Modal open={dirModalOpen} onClose={() => setDirModalOpen(false)} title="Buat Folder Media Baru">
                <form onSubmit={handleCreateDir} className="space-y-4">
                    <div>
                        <label htmlFor="dir_name" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Nama Direktori Media
                        </label>
                        <input
                            id="dir_name"
                            type="text"
                            value={dirForm.data.name}
                            onChange={(e) => dirForm.setData('name', e.target.value)}
                            placeholder="Contoh: PAS Bahasa Arab XII 2026"
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {dirForm.errors.name && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{dirForm.errors.name}</p>
                        )}
                    </div>
                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-4">
                        <button
                            type="button"
                            onClick={() => setDirModalOpen(false)}
                            className="rounded-lg border border-[#DCE2DA] px-4 py-2 text-xs font-semibold text-[#182019]"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={dirForm.processing}
                            className="rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            Buat Folder
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={Boolean(deleteDir)}
                onClose={() => setDeleteDir(null)}
                onConfirm={confirmDeleteDirectory}
                processing={deleting}
                title="Hapus Direktori Media?"
                message={`Seluruh file di dalam folder "${deleteDir?.name ?? ''}" akan ikut dihapus.`}
            />

            <ConfirmDialog
                open={Boolean(deleteFile)}
                onClose={() => setDeleteFile(null)}
                onConfirm={confirmDeleteFile}
                processing={deleting}
                title="Hapus File Media?"
                message={`File "${deleteFile?.filename ?? ''}" akan dihapus dari penyimpanan.`}
            />
        </StaffLayout>
    );
}
