import { router } from '@inertiajs/react';
import { Check, Image as ImageIcon, Music, Upload } from 'lucide-react';
import { useState, type ChangeEvent } from 'react';

import { Modal } from '@/components/Modal';

export interface MediaFileItem {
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

interface MediaPickerModalProps {
    open: boolean;
    onClose: () => void;
    directoryId: string;
    directoryName: string;
    kind: 'image' | 'audio';
    files: MediaFileItem[];
    onSelect: (file: MediaFileItem) => void;
}

export function MediaPickerModal({
    open,
    onClose,
    directoryId,
    directoryName,
    kind,
    files,
    onSelect,
}: MediaPickerModalProps) {
    const [uploading, setUploading] = useState(false);
    const [errorMessage, setErrorMessage] = useState<string | null>(null);

    const filteredFiles = files.filter((f) => (kind === 'image' ? f.is_image : f.is_audio));

    function handleUpload(event: ChangeEvent<HTMLInputElement>) {
        const picked = event.target.files?.[0];
        if (!picked) return;

        setUploading(true);
        setErrorMessage(null);
        router.post(
            '/media/files',
            { directory_id: directoryId, file: picked },
            {
                forceFormData: true,
                preserveScroll: true,
                preserveState: true,
                onError: (errors) => {
                    const first = Object.values(errors)[0];
                    setErrorMessage(typeof first === 'string' ? first : 'Gagal mengunggah file media.');
                },
                onFinish: () => {
                    setUploading(false);
                    event.target.value = '';
                },
            },
        );
    }

    return (
        <Modal
            open={open}
            onClose={onClose}
            title={kind === 'image' ? 'Pilih / Unggah Gambar Soal (Auto-WebP)' : 'Pilih / Unggah Audio Listening'}
            subtitle={`Direktori Bank: ${directoryName}`}
            maxWidthClass="max-w-3xl"
        >
            <div className="space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-dashed border-[#DCE2DA] bg-[#F7F8F6] p-3">
                    <div className="text-xs text-[#526055]">
                        {kind === 'image'
                            ? 'PNG, JPG, GIF, WebP (otomatis dikonversi ke WebP hemat bandwidth LAN).'
                            : 'MP3, WAV, OGG, M4A (maks. 15 MB per file).'}
                    </div>
                    <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[#54A042] px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-[#3F7F30]">
                        <Upload className="h-3.5 w-3.5" strokeWidth={1.75} />
                        {uploading ? 'Mengunggah...' : 'Unggah File Baru'}
                        <input
                            type="file"
                            className="hidden"
                            accept={kind === 'image' ? 'image/*' : 'audio/*,.mp3,.wav,.ogg,.m4a'}
                            onChange={handleUpload}
                            disabled={uploading}
                        />
                    </label>
                </div>

                {errorMessage && (
                    <div className="rounded-lg border border-[#F8CACA] bg-[#FDECEC] px-3 py-2 text-xs text-[#961B1B]">
                        {errorMessage}
                    </div>
                )}

                {filteredFiles.length === 0 ? (
                    <div className="flex flex-col items-center justify-center rounded-lg border border-[#DCE2DA] py-10 text-center text-xs text-[#526055]">
                        {kind === 'image' ? (
                            <ImageIcon className="mb-2 h-6 w-6 text-[#526055]/60" strokeWidth={1.75} />
                        ) : (
                            <Music className="mb-2 h-6 w-6 text-[#526055]/60" strokeWidth={1.75} />
                        )}
                        Belum ada file {kind === 'image' ? 'gambar' : 'audio'} di direktori ini. Unggah di atas untuk
                        memulai.
                    </div>
                ) : kind === 'image' ? (
                    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4">
                        {filteredFiles.map((file) => (
                            <button
                                key={file.id}
                                type="button"
                                onClick={() => {
                                    onSelect(file);
                                    onClose();
                                }}
                                className="group flex flex-col overflow-hidden rounded-lg border border-[#DCE2DA] bg-white text-left transition hover:border-[#54A042] hover:bg-[#EAF4E7]/40"
                            >
                                <div className="flex h-28 w-full items-center justify-center bg-[#F7F8F6] p-2">
                                    <img
                                        src={file.url}
                                        alt={file.filename}
                                        className="max-h-full max-w-full object-contain"
                                    />
                                </div>
                                <div className="flex items-center justify-between gap-1 border-t border-[#DCE2DA] px-2.5 py-1.5">
                                    <span className="truncate font-mono text-[11px] text-[#182019]">
                                        {file.filename}
                                    </span>
                                    <Check
                                        className="h-3.5 w-3.5 shrink-0 text-[#54A042] opacity-0 group-hover:opacity-100"
                                        strokeWidth={2}
                                    />
                                </div>
                            </button>
                        ))}
                    </div>
                ) : (
                    <div className="divide-y divide-[#DCE2DA] rounded-lg border border-[#DCE2DA]">
                        {filteredFiles.map((file) => (
                            <div
                                key={file.id}
                                className="flex flex-wrap items-center justify-between gap-3 px-3 py-2.5 hover:bg-[#F7F8F6]"
                            >
                                <div className="flex min-w-0 flex-1 items-center gap-2.5">
                                    <Music className="h-4 w-4 shrink-0 text-[#2E6B20]" strokeWidth={1.75} />
                                    <div className="min-w-0">
                                        <p className="truncate font-mono text-xs font-semibold text-[#182019]">
                                            {file.filename}
                                        </p>
                                        <p className="font-mono text-[11px] text-[#526055]">{file.url}</p>
                                    </div>
                                </div>
                                <audio controls src={file.url} className="h-8 max-w-[220px]" />
                                <button
                                    type="button"
                                    onClick={() => {
                                        onSelect(file);
                                        onClose();
                                    }}
                                    className="rounded-lg bg-[#54A042] px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                                >
                                    Pilih Audio
                                </button>
                            </div>
                        ))}
                    </div>
                )}
            </div>
        </Modal>
    );
}
