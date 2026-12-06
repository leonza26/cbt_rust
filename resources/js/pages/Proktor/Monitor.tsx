import { Head, Link, router } from '@inertiajs/react';
import {
    Activity,
    AlertTriangle,
    ClockPlus,
    KeyRound,
    Printer,
    RefreshCw,
    RotateCcw,
    Search,
    ShieldCheck,
    SquareCheckBig,
    Unlock,
    XCircle,
} from 'lucide-react';
import { useCallback, useEffect, useMemo, useState, type FormEvent } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Modal } from '@/components/Modal';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface ScheduleOption {
    id: string;
    alias: string;
    event_name: string | null;
    status: string;
    active_session: number;
}

interface TokenSummary {
    id: string;
    token: string;
    is_released: boolean;
    expires_at: string | null;
}

interface MonitorStudentRow {
    student_exam_id: string | null;
    student_id: string;
    exam_number: string;
    name: string;
    department_name: string;
    session_number: number;
    live_status: 'blocked' | 'finished' | 'idle' | 'online' | 'standby' | 'not_started';
    answered_count: number;
    total_questions: number;
    remaining_seconds: number;
    extra_minutes: number;
    tab_leave_count: number;
    max_tab_leaves: number;
    client_ip: string;
    client_browser: string;
    antiblock: boolean;
    block_reason: string | null;
}

interface MonitorCounts {
    total: number;
    online: number;
    idle: number;
    tab_warning: number;
    blocked: number;
    finished: number;
    not_started: number;
}

interface ProctorEventItem {
    kind: string;
    schedule_id: string;
    student_id: string | null;
    student_name: string | null;
    exam_number: string | null;
    message: string;
    severity: string;
    timestamp: string;
}

interface MonitorSnapshot {
    schedule_id: string;
    schedule_alias: string;
    active_session: number;
    selected_session: number;
    counts: MonitorCounts;
    rows: MonitorStudentRow[];
    recent_alerts: ProctorEventItem[];
}

interface MonitorProps {
    schedules: ScheduleOption[];
    snapshot: MonitorSnapshot | null;
    activeToken: TokenSummary | null;
}

function formatClock(totalSeconds: number): string {
    const clamped = Math.max(0, totalSeconds);
    const hrs = Math.floor(clamped / 3600);
    const mins = Math.floor((clamped % 3600) / 60);
    const secs = clamped % 60;
    if (hrs > 0) {
        return `${String(hrs).padStart(2, '0')}:${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
    }
    return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

export default function ProktorMonitor({ schedules, snapshot: initialSnapshot, activeToken }: MonitorProps) {
    const [snapshot, setSnapshot] = useState<MonitorSnapshot | null>(initialSnapshot);
    const [sseConnected, setSseConnected] = useState(false);
    const [statusFilter, setStatusFilter] = useState<string>('all');
    const [search, setSearch] = useState('');
    const [selectedStudentIds, setSelectedStudentIds] = useState<string[]>([]);
    const [extraTimeModal, setExtraTimeModal] = useState<MonitorStudentRow | null>(null);
    const [extraMinutes, setExtraMinutes] = useState(15);
    const [confirmAction, setConfirmAction] = useState<{
        kind: 'force_finish' | 'reset';
        row: MonitorStudentRow;
    } | null>(null);
    const [processingAction, setProcessingAction] = useState(false);

    useEffect(() => {
        setSnapshot(initialSnapshot);
        setSelectedStudentIds([]);
    }, [initialSnapshot]);

    const selectedScheduleId = snapshot?.schedule_id ?? schedules[0]?.id ?? null;
    const selectedSession = snapshot?.selected_session ?? 1;

    const refreshSnapshot = useCallback(async () => {
        if (!selectedScheduleId) return;
        const resp = await fetch(`/proktor/schedules/${selectedScheduleId}/snapshot.json?session=${selectedSession}`, {
            headers: { Accept: 'application/json' },
        });
        if (resp.ok) {
            const next = (await resp.json()) as MonitorSnapshot;
            setSnapshot(next);
        }
    }, [selectedScheduleId, selectedSession]);

    useEffect(() => {
        if (!selectedScheduleId) return;
        const source = new EventSource(`/proktor/schedules/${selectedScheduleId}/stream`);

        source.addEventListener('connected', () => {
            setSseConnected(true);
        });

        source.addEventListener('proctor', (event) => {
            try {
                const payload = JSON.parse((event as MessageEvent<string>).data) as ProctorEventItem;
                if (payload.kind !== 'heartbeat' && payload.kind !== 'progress') {
                    setSnapshot((prev) =>
                        prev
                            ? {
                                  ...prev,
                                  recent_alerts: [payload, ...prev.recent_alerts].slice(0, 35),
                              }
                            : prev,
                    );
                }
                void refreshSnapshot();
            } catch {
                // Ignore malformed SSE ping payload
            }
        });

        source.onerror = () => {
            setSseConnected(false);
        };

        return () => {
            setSseConnected(false);
            source.close();
        };
    }, [selectedScheduleId, refreshSnapshot]);

    const rows = useMemo(() => {
        if (!snapshot) return [];
        const needle = search.trim().toLowerCase();
        return snapshot.rows.filter((r) => {
            if (statusFilter === 'tab_warning' && !(r.tab_leave_count > 0 && r.live_status !== 'blocked')) {
                return false;
            } else if (
                statusFilter === 'not_started' &&
                r.live_status !== 'not_started' &&
                r.live_status !== 'standby'
            ) {
                return false;
            } else if (
                statusFilter !== 'all' &&
                statusFilter !== 'tab_warning' &&
                statusFilter !== 'not_started' &&
                r.live_status !== statusFilter
            ) {
                return false;
            }
            if (!needle) return true;
            return r.name.toLowerCase().includes(needle) || r.exam_number.toLowerCase().includes(needle);
        });
    }, [snapshot, statusFilter, search]);

    function switchSchedule(scheduleId: string, session?: number) {
        router.get('/proktor/monitor', session ? { schedule_id: scheduleId, session } : { schedule_id: scheduleId }, {
            preserveState: false,
        });
    }

    function submitExtraTime(event: FormEvent) {
        event.preventDefault();
        if (!extraTimeModal?.student_exam_id) return;
        router.post(
            `/proktor/student-exams/${extraTimeModal.student_exam_id}/extra-time`,
            { minutes: extraMinutes },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setExtraTimeModal(null);
                    void refreshSnapshot();
                },
            },
        );
    }

    function executeConfirmAction() {
        if (!confirmAction?.row.student_exam_id) return;
        setProcessingAction(true);
        const url =
            confirmAction.kind === 'force_finish'
                ? `/proktor/student-exams/${confirmAction.row.student_exam_id}/force-finish`
                : `/proktor/student-exams/${confirmAction.row.student_exam_id}/reset`;

        router.post(
            url,
            {},
            {
                preserveScroll: true,
                onFinish: () => {
                    setProcessingAction(false);
                    setConfirmAction(null);
                    void refreshSnapshot();
                },
            },
        );
    }

    return (
        <StaffLayout title="Live Monitor Proktor">
            <Head title="Live Monitor Proktor" />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <div className="flex flex-wrap items-center gap-2.5">
                    <select
                        value={selectedScheduleId ?? ''}
                        onChange={(e) => switchSchedule(e.target.value)}
                        className="h-9 min-w-[230px] rounded-lg border border-[#DCE2DA] bg-white px-3 text-sm font-semibold text-[#182019]"
                    >
                        {schedules.length === 0 ? (
                            <option value="">Belum ada jadwal</option>
                        ) : (
                            schedules.map((s) => (
                                <option key={s.id} value={s.id}>
                                    {s.alias} {s.status === 'active' ? '• AKTIF' : ''}
                                </option>
                            ))
                        )}
                    </select>

                    <StatusBadge tone={sseConnected ? 'emerald' : 'amber'}>
                        <Activity className="h-3.5 w-3.5" strokeWidth={1.75} />
                        {sseConnected ? 'Live SSE Terhubung' : 'Sinkronisasi SSE...'}
                    </StatusBadge>

                    {snapshot && (
                        <div className="inline-flex overflow-hidden rounded-lg border border-[#DCE2DA]">
                            {[1, 2, 3, 4].map((sess) => (
                                <button
                                    key={sess}
                                    type="button"
                                    onClick={() => switchSchedule(snapshot.schedule_id, sess)}
                                    className={`px-3 py-1.5 text-xs font-semibold transition ${
                                        snapshot.selected_session === sess
                                            ? 'bg-[#54A042] text-white'
                                            : 'bg-white text-[#526055] hover:bg-[#EEF2ED]'
                                    }`}
                                >
                                    Sesi {sess}
                                </button>
                            ))}
                        </div>
                    )}
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    <div className="flex items-center gap-2 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3 py-1.5">
                        <KeyRound className="h-3.5 w-3.5 text-[#2E6B20]" strokeWidth={1.75} />
                        <span className="text-xs text-[#526055]">Token:</span>
                        <span className="font-mono text-sm font-bold tracking-widest text-[#182019]">
                            {activeToken ? activeToken.token : '------'}
                        </span>
                    </div>
                    <button
                        type="button"
                        onClick={() => router.post('/proktor/tokens/release', {}, { preserveScroll: true })}
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                    >
                        <RefreshCw className="h-3.5 w-3.5" strokeWidth={1.75} />
                        Rilis Token
                    </button>
                    {activeToken && (
                        <button
                            type="button"
                            onClick={() => router.post('/proktor/tokens/revoke', {}, { preserveScroll: true })}
                            className="inline-flex h-9 items-center gap-1 rounded-lg border border-[#F8CACA] px-3 text-xs font-semibold text-[#C82828] hover:bg-[#FDECEC]"
                        >
                            <XCircle className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Tarik
                        </button>
                    )}
                    {snapshot && (
                        <Link
                            href={`/proktor/schedules/${snapshot.schedule_id}/attendance?session=${snapshot.selected_session}`}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                        >
                            <Printer className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Absensi A4
                        </Link>
                    )}
                </div>
            </div>

            {!snapshot ? (
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-10 text-center text-sm text-[#526055]">
                    Buat dan aktifkan jadwal ujian terlebih dahulu pada menu Jadwal &amp; Sesi.
                </div>
            ) : (
                <div className="grid grid-cols-1 gap-4 xl:grid-cols-[1fr_320px]">
                    <div className="space-y-3">
                        <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-[#DCE2DA] bg-white p-3.5">
                            <div className="flex flex-wrap gap-1.5">
                                {[
                                    { key: 'all', label: `Semua ${snapshot.counts.total}` },
                                    { key: 'online', label: `Online ${snapshot.counts.online}` },
                                    { key: 'idle', label: `Idle ${snapshot.counts.idle}` },
                                    { key: 'tab_warning', label: `Peringatan Tab ${snapshot.counts.tab_warning}` },
                                    { key: 'blocked', label: `Terblokir ${snapshot.counts.blocked}` },
                                    { key: 'finished', label: `Selesai ${snapshot.counts.finished}` },
                                    { key: 'not_started', label: `Belum Mulai ${snapshot.counts.not_started}` },
                                ].map((pill) => (
                                    <button
                                        key={pill.key}
                                        type="button"
                                        onClick={() => setStatusFilter(pill.key)}
                                        className={`rounded-lg border px-2.5 py-1 text-xs font-semibold transition ${
                                            statusFilter === pill.key
                                                ? 'border-[#54A042] bg-[#54A042] text-white'
                                                : 'border-[#DCE2DA] bg-white text-[#526055] hover:bg-[#EEF2ED]'
                                        }`}
                                    >
                                        {pill.label}
                                    </button>
                                ))}
                            </div>

                            <div className="flex flex-wrap items-center gap-2">
                                <div className="relative">
                                    <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-[#526055]" />
                                    <input
                                        type="text"
                                        value={search}
                                        onChange={(e) => setSearch(e.target.value)}
                                        placeholder="Cari peserta..."
                                        className="h-8 w-44 rounded-lg border border-[#DCE2DA] pr-2.5 pl-8 text-xs focus:border-[#54A042] focus:outline-none"
                                    />
                                </div>
                                {selectedStudentIds.length > 0 && (
                                    <>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(
                                                    '/proktor/students/bulk-unblock',
                                                    { student_ids: selectedStudentIds },
                                                    {
                                                        preserveScroll: true,
                                                        onSuccess: () => {
                                                            setSelectedStudentIds([]);
                                                            void refreshSnapshot();
                                                        },
                                                    },
                                                )
                                            }
                                            className="h-8 rounded-lg bg-[#54A042] px-2.5 text-xs font-semibold text-white"
                                        >
                                            Unblock ({selectedStudentIds.length})
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(
                                                    '/students/reset-login',
                                                    { ids: selectedStudentIds },
                                                    {
                                                        preserveScroll: true,
                                                        onSuccess: () => {
                                                            setSelectedStudentIds([]);
                                                            void refreshSnapshot();
                                                        },
                                                    },
                                                )
                                            }
                                            className="h-8 rounded-lg border border-[#DCE2DA] px-2.5 text-xs font-semibold text-[#182019]"
                                        >
                                            Reset Login
                                        </button>
                                    </>
                                )}
                            </div>
                        </div>

                        <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                            <div className="overflow-x-auto">
                                <table className="w-full min-w-[780px] text-left text-xs">
                                    <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED]/70 font-semibold uppercase tracking-wide text-[#526055]">
                                        <tr>
                                            <th className="w-8 px-3 py-3">
                                                <input
                                                    type="checkbox"
                                                    checked={
                                                        rows.length > 0 && selectedStudentIds.length === rows.length
                                                    }
                                                    onChange={() =>
                                                        setSelectedStudentIds(
                                                            selectedStudentIds.length === rows.length
                                                                ? []
                                                                : rows.map((r) => r.student_id),
                                                        )
                                                    }
                                                    className="h-3.5 w-3.5 accent-[#54A042]"
                                                />
                                            </th>
                                            <th className="px-3 py-3">Peserta</th>
                                            <th className="px-3 py-3">Status</th>
                                            <th className="px-3 py-3">Progres</th>
                                            <th className="px-3 py-3">Sisa Waktu</th>
                                            <th className="px-3 py-3">Tab</th>
                                            <th className="px-3 py-3 text-right">Intervensi</th>
                                        </tr>
                                    </thead>
                                    <tbody className="divide-y divide-[#DCE2DA]">
                                        {rows.length === 0 ? (
                                            <tr>
                                                <td
                                                    colSpan={7}
                                                    className="px-4 py-10 text-center text-sm text-[#526055]"
                                                >
                                                    Tidak ada peserta di Sesi {snapshot.selected_session} yang cocok.
                                                </td>
                                            </tr>
                                        ) : (
                                            rows.map((row) => {
                                                const pct =
                                                    row.total_questions > 0
                                                        ? Math.round((row.answered_count / row.total_questions) * 100)
                                                        : 0;
                                                return (
                                                    <tr key={row.student_id} className="hover:bg-[#F7F8F6]/80">
                                                        <td className="px-3 py-2.5">
                                                            <input
                                                                type="checkbox"
                                                                checked={selectedStudentIds.includes(row.student_id)}
                                                                onChange={() =>
                                                                    setSelectedStudentIds((prev) =>
                                                                        prev.includes(row.student_id)
                                                                            ? prev.filter((id) => id !== row.student_id)
                                                                            : [...prev, row.student_id],
                                                                    )
                                                                }
                                                                className="h-3.5 w-3.5 accent-[#54A042]"
                                                            />
                                                        </td>
                                                        <td className="px-3 py-2.5">
                                                            <div className="font-semibold text-[#182019]">
                                                                {row.name}
                                                            </div>
                                                            <div className="font-mono text-[11px] text-[#526055]">
                                                                {row.exam_number} • {row.department_name}
                                                            </div>
                                                        </td>
                                                        <td className="px-3 py-2.5">
                                                            {row.live_status === 'blocked' ? (
                                                                <StatusBadge tone="crimson">Terblokir</StatusBadge>
                                                            ) : row.live_status === 'online' ? (
                                                                <StatusBadge tone="emerald">Online</StatusBadge>
                                                            ) : row.live_status === 'idle' ? (
                                                                <StatusBadge tone="amber">Idle</StatusBadge>
                                                            ) : row.live_status === 'finished' ? (
                                                                <StatusBadge tone="blue">Selesai</StatusBadge>
                                                            ) : row.live_status === 'standby' ? (
                                                                <StatusBadge tone="neutral">Standby</StatusBadge>
                                                            ) : (
                                                                <StatusBadge tone="neutral">Belum Login</StatusBadge>
                                                            )}
                                                        </td>
                                                        <td className="px-3 py-2.5">
                                                            <div className="flex items-center gap-2">
                                                                <div className="h-1.5 w-16 overflow-hidden rounded-full bg-[#DCE2DA]">
                                                                    <div
                                                                        className="h-full bg-[#54A042]"
                                                                        style={{ width: `${pct}%` }}
                                                                    />
                                                                </div>
                                                                <span className="font-mono text-[11px]">
                                                                    {row.answered_count}/{row.total_questions}
                                                                </span>
                                                            </div>
                                                        </td>
                                                        <td className="px-3 py-2.5 font-mono font-semibold text-[#182019]">
                                                            {formatClock(row.remaining_seconds)}
                                                            {row.extra_minutes > 0 && (
                                                                <span className="ml-1 text-[10px] text-[#2E6B20]">
                                                                    (+{row.extra_minutes}m)
                                                                </span>
                                                            )}
                                                        </td>
                                                        <td className="px-3 py-2.5 font-mono">
                                                            <span
                                                                className={
                                                                    row.tab_leave_count > 0
                                                                        ? 'font-bold text-[#C82828]'
                                                                        : 'text-[#526055]'
                                                                }
                                                            >
                                                                {row.tab_leave_count}/{row.max_tab_leaves}
                                                            </span>
                                                        </td>
                                                        <td className="px-3 py-2.5">
                                                            <div className="flex justify-end gap-1">
                                                                {row.live_status === 'blocked' && (
                                                                    <button
                                                                        type="button"
                                                                        onClick={() =>
                                                                            router.post(
                                                                                `/students/${row.student_id}/unblock`,
                                                                                {},
                                                                                {
                                                                                    preserveScroll: true,
                                                                                    onSuccess: () =>
                                                                                        void refreshSnapshot(),
                                                                                },
                                                                            )
                                                                        }
                                                                        className="inline-flex h-7 items-center gap-1 rounded bg-[#54A042] px-2 font-semibold text-white"
                                                                    >
                                                                        <Unlock className="h-3 w-3" />
                                                                        Unblock
                                                                    </button>
                                                                )}
                                                                {row.student_exam_id &&
                                                                    row.live_status !== 'finished' && (
                                                                        <>
                                                                            <button
                                                                                type="button"
                                                                                onClick={() => {
                                                                                    setExtraMinutes(15);
                                                                                    setExtraTimeModal(row);
                                                                                }}
                                                                                title="Tambah Waktu"
                                                                                className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] bg-white px-2 font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                                            >
                                                                                <ClockPlus className="h-3 w-3" />
                                                                                +Waktu
                                                                            </button>
                                                                            <button
                                                                                type="button"
                                                                                onClick={() =>
                                                                                    setConfirmAction({
                                                                                        kind: 'force_finish',
                                                                                        row,
                                                                                    })
                                                                                }
                                                                                title="Tutup Paksa Ujian"
                                                                                className="inline-flex h-7 items-center gap-1 rounded border border-[#FDE68A] bg-[#FEF3C7] px-2 font-semibold text-[#92400E]"
                                                                            >
                                                                                <SquareCheckBig className="h-3 w-3" />
                                                                                Selesai
                                                                            </button>
                                                                        </>
                                                                    )}
                                                                {row.student_exam_id && (
                                                                    <button
                                                                        type="button"
                                                                        onClick={() =>
                                                                            setConfirmAction({ kind: 'reset', row })
                                                                        }
                                                                        title="Reset Ujian Ulang"
                                                                        className="inline-flex h-7 w-7 items-center justify-center rounded border border-[#F8CACA] text-[#C82828] hover:bg-[#FDECEC]"
                                                                    >
                                                                        <RotateCcw className="h-3 w-3" />
                                                                    </button>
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
                        </div>
                    </div>

                    {/* Right Real-Time Alert Feed */}
                    <aside className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                        <div className="mb-3 flex items-center justify-between border-b border-[#DCE2DA] pb-2.5">
                            <span className="text-xs font-bold uppercase tracking-wide text-[#182019]">
                                Peringatan Real-Time
                            </span>
                            <StatusBadge tone={snapshot.recent_alerts.length > 0 ? 'crimson' : 'emerald'}>
                                {snapshot.recent_alerts.length}
                            </StatusBadge>
                        </div>

                        {snapshot.recent_alerts.length === 0 ? (
                            <div className="py-10 text-center text-xs text-[#526055]">
                                <ShieldCheck className="mx-auto mb-2 h-6 w-6 text-[#54A042]" strokeWidth={1.75} />
                                Belum ada peringatan aktivitas pada jadwal ini.
                            </div>
                        ) : (
                            <div className="max-h-[62dvh] space-y-2.5 overflow-y-auto pr-1">
                                {snapshot.recent_alerts.map((evt, idx) => (
                                    <div
                                        key={idx}
                                        className={`rounded-lg border p-2.5 text-xs ${
                                            evt.severity === 'danger'
                                                ? 'border-[#F8CACA] bg-[#FDECEC]'
                                                : evt.severity === 'warning'
                                                  ? 'border-[#FDE68A] bg-[#FEF3C7]'
                                                  : 'border-[#DCE2DA] bg-[#F7F8F6]'
                                        }`}
                                    >
                                        <div className="flex items-center justify-between gap-2 font-semibold text-[#182019]">
                                            <span className="truncate">{evt.student_name ?? 'Jadwal'}</span>
                                            <span className="font-mono text-[10px] text-[#526055]">
                                                {evt.timestamp}
                                            </span>
                                        </div>
                                        {evt.exam_number && (
                                            <div className="font-mono text-[11px] text-[#526055]">
                                                {evt.exam_number}
                                            </div>
                                        )}
                                        <p className="mt-1 flex items-start gap-1.5 text-[11px] text-[#182019]">
                                            <AlertTriangle className="mt-0.5 h-3 w-3 shrink-0" />
                                            <span>{evt.message}</span>
                                        </p>
                                    </div>
                                ))}
                            </div>
                        )}
                    </aside>
                </div>
            )}

            <Modal
                open={extraTimeModal !== null}
                onClose={() => setExtraTimeModal(null)}
                title={`Tambah Waktu — ${extraTimeModal?.name ?? ''}`}
            >
                <form onSubmit={submitExtraTime} className="space-y-4">
                    <div>
                        <label className="mb-1 block text-xs font-semibold text-[#182019]">
                            Tambahan Waktu (Menit, 1–120)
                        </label>
                        <input
                            type="number"
                            min={1}
                            max={120}
                            value={extraMinutes}
                            onChange={(e) => setExtraMinutes(Number(e.target.value) || 15)}
                            className="h-9 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm"
                            required
                        />
                    </div>
                    <div className="flex justify-end gap-2 border-t border-[#DCE2DA] pt-3">
                        <button
                            type="button"
                            onClick={() => setExtraTimeModal(null)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-4 text-xs font-semibold"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white"
                        >
                            Tambahkan Waktu
                        </button>
                    </div>
                </form>
            </Modal>

            <ConfirmDialog
                open={confirmAction !== null}
                onClose={() => setConfirmAction(null)}
                onConfirm={executeConfirmAction}
                processing={processingAction}
                confirmLabel={confirmAction?.kind === 'force_finish' ? 'Tutup Paksa' : 'Reset Ujian'}
                title={confirmAction?.kind === 'force_finish' ? 'Tutup Paksa Ujian Peserta' : 'Reset Ujian Peserta'}
                message={
                    confirmAction?.kind === 'force_finish'
                        ? `Ujian ${confirmAction.row.name} akan dihentikan dan langsung dinilai dari jawaban tersimpan.`
                        : `Seluruh jawaban ${confirmAction?.row.name ?? ''} pada jadwal ini akan dihapus agar peserta dapat mengulang ujian.`
                }
            />
        </StaffLayout>
    );
}
