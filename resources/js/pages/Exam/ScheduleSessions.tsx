import { Head, Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft, CopyCheck, FileSpreadsheet, Search, Users } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface SessionStudentItem {
    id: string;
    exam_number: string;
    name: string;
    department_name: string;
    default_session: number;
    assigned_session: number | null;
}

interface ScheduleSessionsProps {
    schedule: {
        id: string;
        alias: string;
        active_session: number;
    };
    students: SessionStudentItem[];
    hasExplicitAssignments: boolean;
}

export default function ScheduleSessions({ schedule, students, hasExplicitAssignments }: ScheduleSessionsProps) {
    const [search, setSearch] = useState('');
    const [selectedIds, setSelectedIds] = useState<string[]>([]);
    const [targetSession, setTargetSession] = useState<number>(schedule.active_session || 1);
    const importForm = useForm<{ file: File | null }>({ file: null });

    const filtered = students.filter((s) => {
        const needle = search.trim().toLowerCase();
        if (!needle) return true;
        return (
            s.name.toLowerCase().includes(needle) ||
            s.exam_number.toLowerCase().includes(needle) ||
            s.department_name.toLowerCase().includes(needle)
        );
    });

    function toggleAll() {
        if (selectedIds.length === filtered.length) {
            setSelectedIds([]);
        } else {
            setSelectedIds(filtered.map((s) => s.id));
        }
    }

    function handleAssign(event: FormEvent) {
        event.preventDefault();
        if (selectedIds.length === 0) return;
        router.post(
            `/schedules/${schedule.id}/sessions/assign`,
            { session_number: targetSession, student_ids: selectedIds },
            { preserveScroll: true, onSuccess: () => setSelectedIds([]) },
        );
    }

    function handleImport(event: FormEvent) {
        event.preventDefault();
        if (!importForm.data.file) return;
        importForm.post(`/schedules/${schedule.id}/sessions/import`, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => importForm.setData('file', null),
        });
    }

    return (
        <StaffLayout title={`Sesi Peserta — ${schedule.alias}`}>
            <Head title={`Sesi Peserta ${schedule.alias}`} />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <div className="flex items-center gap-3">
                    <Link
                        href="/schedules"
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                    >
                        <ArrowLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                        Kembali
                    </Link>
                    <div>
                        <div className="font-mono text-sm font-bold text-[#182019]">{schedule.alias}</div>
                        <div className="text-xs text-[#526055]">
                            {hasExplicitAssignments
                                ? 'Menggunakan penempatan sesi khusus jadwal ini'
                                : 'Belum diset khusus — memakai sesi default profil peserta'}
                        </div>
                    </div>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    <button
                        type="button"
                        onClick={() =>
                            router.post(`/schedules/${schedule.id}/sessions/sync-default`, {}, { preserveScroll: true })
                        }
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                    >
                        <CopyCheck className="h-3.5 w-3.5 text-[#54A042]" strokeWidth={1.75} />
                        Salin dari Sesi Default
                    </button>

                    <form onSubmit={handleImport} className="flex items-center gap-2">
                        <input
                            type="file"
                            accept=".xlsx,.xls"
                            onChange={(e) => importForm.setData('file', e.target.files?.[0] ?? null)}
                            className="w-48 text-xs text-[#526055]"
                        />
                        <button
                            type="submit"
                            disabled={!importForm.data.file || importForm.processing}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-3 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-50"
                        >
                            <FileSpreadsheet className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Import Sesi Excel
                        </button>
                    </form>
                </div>
            </div>

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <div className="relative min-w-[220px] flex-1 max-w-sm">
                    <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#526055]" />
                    <input
                        type="text"
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                        placeholder="Cari nama atau nomor ujian..."
                        className="h-9 w-full rounded-lg border border-[#DCE2DA] pr-3 pl-9 text-sm focus:border-[#54A042] focus:outline-none"
                    />
                </div>

                <form onSubmit={handleAssign} className="flex flex-wrap items-center gap-2">
                    <span className="inline-flex items-center gap-1 text-xs text-[#526055]">
                        <Users className="h-3.5 w-3.5" strokeWidth={1.75} />
                        {selectedIds.length} dipilih →
                    </span>
                    <select
                        value={targetSession}
                        onChange={(e) => setTargetSession(Number(e.target.value))}
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold"
                    >
                        {[1, 2, 3, 4].map((s) => (
                            <option key={s} value={s}>
                                Sesi {s}
                            </option>
                        ))}
                    </select>
                    <button
                        type="submit"
                        disabled={selectedIds.length === 0}
                        className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-50"
                    >
                        Tetapkan Sesi
                    </button>
                </form>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED]/70 text-xs font-semibold uppercase tracking-wide text-[#526055]">
                        <tr>
                            <th className="w-10 px-4 py-3">
                                <input
                                    type="checkbox"
                                    checked={filtered.length > 0 && selectedIds.length === filtered.length}
                                    onChange={toggleAll}
                                    className="h-4 w-4 accent-[#54A042]"
                                />
                            </th>
                            <th className="px-4 py-3">No. Ujian</th>
                            <th className="px-4 py-3">Nama Peserta</th>
                            <th className="px-4 py-3">Jurusan</th>
                            <th className="px-4 py-3">Sesi Profil</th>
                            <th className="px-4 py-3">Sesi Jadwal</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[#DCE2DA]">
                        {filtered.map((stu) => (
                            <tr key={stu.id} className="hover:bg-[#F7F8F6]/70">
                                <td className="px-4 py-2.5">
                                    <input
                                        type="checkbox"
                                        checked={selectedIds.includes(stu.id)}
                                        onChange={() =>
                                            setSelectedIds((prev) =>
                                                prev.includes(stu.id)
                                                    ? prev.filter((id) => id !== stu.id)
                                                    : [...prev, stu.id],
                                            )
                                        }
                                        className="h-4 w-4 accent-[#54A042]"
                                    />
                                </td>
                                <td className="px-4 py-2.5 font-mono text-xs font-semibold text-[#182019]">
                                    {stu.exam_number}
                                </td>
                                <td className="px-4 py-2.5 font-medium text-[#182019]">{stu.name}</td>
                                <td className="px-4 py-2.5 text-xs text-[#526055]">{stu.department_name}</td>
                                <td className="px-4 py-2.5 font-mono text-xs text-[#526055]">
                                    Sesi {stu.default_session}
                                </td>
                                <td className="px-4 py-2.5">
                                    {stu.assigned_session ? (
                                        <StatusBadge tone="emerald">Sesi {stu.assigned_session}</StatusBadge>
                                    ) : (
                                        <StatusBadge tone="neutral">Default ({stu.default_session})</StatusBadge>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </StaffLayout>
    );
}
