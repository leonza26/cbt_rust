import { Head, Link, router, usePage } from '@inertiajs/react';
import { Activity, Building2, KeyRound, RefreshCw, ScrollText } from 'lucide-react';

import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { SharedPageProps } from '@/types';

interface DashboardStats {
    active_schedules: number;
    total_students: number;
    suspended_students: number;
    total_staff: number;
}

interface ScheduleSummary {
    id: string;
    alias: string;
    exam_date: string;
    start_time: string;
    duration_seconds: number;
    active_session: number;
    status: 'inactive' | 'active' | 'finished';
}

interface TokenSummary {
    id: string;
    token: string;
    is_released: boolean;
    expires_at: string | null;
}

interface AuditLogSummary {
    id: number;
    actor_role: string;
    action: string;
    target_type: string;
    created_at: string;
}

interface DashboardProps {
    stats: DashboardStats;
    schedules: ScheduleSummary[];
    activeToken: TokenSummary | null;
    recentLogs: AuditLogSummary[];
}

const SCHEDULE_STATUS_MAP: Record<ScheduleSummary['status'], { label: string; tone: 'emerald' | 'neutral' | 'blue' }> =
    {
        active: { label: 'Berlangsung', tone: 'emerald' },
        inactive: { label: 'Terjadwal', tone: 'neutral' },
        finished: { label: 'Selesai', tone: 'blue' },
    };

export default function Dashboard({ stats, schedules, activeToken, recentLogs }: DashboardProps) {
    const { props } = usePage<SharedPageProps>();
    const isAdmin = props.authUser?.role === 'admin';
    const canProctor = props.authUser?.role === 'admin' || props.authUser?.role === 'proktor';

    const headerActions = (
        <div className="flex items-center gap-2">
            {canProctor && (
                <button
                    type="button"
                    onClick={() => router.post('/proktor/tokens/release', {}, { preserveScroll: true })}
                    className="inline-flex items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 py-2 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                >
                    <RefreshCw className="h-3.5 w-3.5" strokeWidth={1.75} />
                    <span>Rilis Token Baru</span>
                </button>
            )}
            {isAdmin && (
                <Link
                    href="/settings/school-profile"
                    className="inline-flex items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3.5 py-2 text-xs font-semibold text-[#182019] transition hover:bg-[#EEF2ED]"
                >
                    <Building2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                    <span>Profil Sekolah</span>
                </Link>
            )}
        </div>
    );

    return (
        <StaffLayout title="Dashboard Operasional" actions={headerActions}>
            <Head title={`Dashboard Operasional — ${props.appName}`} />

            <div className="grid grid-cols-1 overflow-hidden rounded-xl border border-[#DCE2DA] bg-white sm:grid-cols-2 lg:grid-cols-4">
                <div className="border-b border-[#DCE2DA] px-5 py-4 sm:border-r lg:border-b-0">
                    <div className="text-xs font-medium text-[#526055]">Jadwal Ujian Aktif</div>
                    <div className="mt-2 flex items-center justify-between">
                        <span className="font-mono text-2xl font-bold tabular-nums text-[#182019]">
                            {stats.active_schedules}
                        </span>
                        <StatusBadge tone={stats.active_schedules > 0 ? 'emerald' : 'neutral'}>
                            {stats.active_schedules > 0 ? 'Berjalan' : 'Siap'}
                        </StatusBadge>
                    </div>
                </div>

                <div className="border-b border-[#DCE2DA] px-5 py-4 lg:border-r lg:border-b-0">
                    <div className="text-xs font-medium text-[#526055]">Peserta Terdaftar</div>
                    <div className="mt-2 flex items-center justify-between">
                        <span className="font-mono text-2xl font-bold tabular-nums text-[#182019]">
                            {stats.total_students}
                        </span>
                        <StatusBadge tone="blue">Aktif</StatusBadge>
                    </div>
                </div>

                <div className="border-b border-[#DCE2DA] px-5 py-4 sm:border-r sm:border-b-0">
                    <div className="text-xs font-medium text-[#526055]">Peserta Terblokir</div>
                    <div className="mt-2 flex items-center justify-between">
                        <span className="font-mono text-2xl font-bold tabular-nums text-[#182019]">
                            {stats.suspended_students}
                        </span>
                        <StatusBadge tone={stats.suspended_students > 0 ? 'crimson' : 'neutral'}>
                            {stats.suspended_students > 0 ? 'Intervensi' : 'Aman'}
                        </StatusBadge>
                    </div>
                </div>

                <div className="px-5 py-4">
                    <div className="text-xs font-medium text-[#526055]">Akun Staf Aktif</div>
                    <div className="mt-2 flex items-center justify-between">
                        <span className="font-mono text-2xl font-bold tabular-nums text-[#182019]">
                            {stats.total_staff}
                        </span>
                        <StatusBadge tone="neutral">Admin / Proktor / Guru</StatusBadge>
                    </div>
                </div>
            </div>

            <div className="mt-6 grid grid-cols-1 gap-6 lg:grid-cols-12">
                <section className="rounded-xl border border-[#DCE2DA] bg-white lg:col-span-8">
                    <div className="flex items-center justify-between border-b border-[#DCE2DA] px-5 py-4">
                        <div>
                            <h2 className="text-base font-semibold text-[#182019]">Daftar Jadwal Ujian</h2>
                            <p className="mt-0.5 text-xs text-[#526055]">
                                Ringkasan jadwal ujian aktif dan terjadwal di {props.school.school_name}.
                            </p>
                        </div>
                        {canProctor && (
                            <Link href="/schedules" className="text-xs font-semibold text-[#2E6B20] hover:underline">
                                Lihat Semua Jadwal
                            </Link>
                        )}
                    </div>

                    {schedules.length === 0 ? (
                        <div className="px-5 py-10 text-center">
                            <p className="text-sm font-medium text-[#182019]">Belum ada jadwal ujian terdaftar</p>
                            <p className="mt-1 text-xs text-[#526055]">
                                Buat jadwal pada menu Jadwal &amp; Sesi atau jalankan migrasi data legacy.
                            </p>
                        </div>
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full min-w-[600px] text-left text-sm">
                                <thead className="border-b border-[#DCE2DA] bg-[#EEF2ED] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                    <tr>
                                        <th className="px-5 py-3">Jadwal & Tanggal</th>
                                        <th className="px-4 py-3">Sesi</th>
                                        <th className="px-4 py-3">Durasi</th>
                                        <th className="px-4 py-3">Status</th>
                                        {canProctor && <th className="px-4 py-3 text-right">Aksi</th>}
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-[#DCE2DA]">
                                    {schedules.map((schedule) => {
                                        const badge = SCHEDULE_STATUS_MAP[schedule.status];
                                        const minutes = Math.round(schedule.duration_seconds / 60);
                                        return (
                                            <tr key={schedule.id} className="hover:bg-[#F7F8F6]">
                                                <td className="px-5 py-3.5">
                                                    <div className="font-semibold text-[#182019]">{schedule.alias}</div>
                                                    <div className="mt-0.5 font-mono text-xs text-[#526055]">
                                                        {schedule.exam_date} • {schedule.start_time}
                                                    </div>
                                                </td>
                                                <td className="px-4 py-3.5 text-[#182019]">
                                                    Sesi {schedule.active_session}
                                                </td>
                                                <td className="px-4 py-3.5 font-mono text-xs tabular-nums text-[#526055]">
                                                    {minutes} menit
                                                </td>
                                                <td className="px-4 py-3.5">
                                                    <StatusBadge tone={badge.tone}>{badge.label}</StatusBadge>
                                                </td>
                                                {canProctor && (
                                                    <td className="px-4 py-3.5 text-right">
                                                        <Link
                                                            href={`/proktor/monitor?schedule_id=${schedule.id}`}
                                                            className="inline-flex items-center gap-1 rounded-lg border border-[#DCE2DA] px-2.5 py-1 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                        >
                                                            <Activity
                                                                className="h-3.5 w-3.5 text-[#54A042]"
                                                                strokeWidth={1.75}
                                                            />
                                                            Monitor
                                                        </Link>
                                                    </td>
                                                )}
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </table>
                        </div>
                    )}
                </section>

                <div className="space-y-6 lg:col-span-4">
                    <section className="rounded-xl border border-[#DCE2DA] bg-white p-5">
                        <div className="flex items-center justify-between">
                            <div className="flex items-center gap-2">
                                <KeyRound className="h-4 w-4 text-[#54A042]" strokeWidth={1.75} />
                                <h2 className="text-base font-semibold text-[#182019]">Token Ujian Aktif</h2>
                            </div>
                            <StatusBadge tone={activeToken ? 'emerald' : 'neutral'}>
                                {activeToken ? 'Dirilis' : 'Belum Dirilis'}
                            </StatusBadge>
                        </div>

                        <div className="mt-4 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-4 py-4 text-center">
                            <div className="text-[11px] font-semibold uppercase tracking-wider text-[#526055]">
                                KODE TOKEN PESERTA
                            </div>
                            <div className="mt-1.5 font-mono text-2xl font-bold tracking-[0.25em] tabular-nums text-[#182019]">
                                {activeToken ? activeToken.token : '------'}
                            </div>
                            <p className="mt-1.5 text-xs text-[#526055]">
                                {activeToken
                                    ? 'Token aktif untuk verifikasi masuk ujian.'
                                    : 'Token akan muncul setelah dirilis Admin / Proktor.'}
                            </p>
                            {canProctor && (
                                <button
                                    type="button"
                                    onClick={() => router.post('/proktor/tokens/release', {}, { preserveScroll: true })}
                                    className="mt-3 w-full rounded-lg border border-[#DCE2DA] bg-white py-2 text-xs font-semibold text-[#182019] transition hover:bg-[#F7F8F6]"
                                >
                                    Rilis Token Baru
                                </button>
                            )}
                        </div>
                    </section>

                    <section className="rounded-xl border border-[#DCE2DA] bg-white">
                        <div className="flex items-center gap-2 border-b border-[#DCE2DA] px-5 py-4">
                            <ScrollText className="h-4 w-4 text-[#54A042]" strokeWidth={1.75} />
                            <h2 className="text-base font-semibold text-[#182019]">Log Audit Terbaru</h2>
                        </div>

                        {recentLogs.length === 0 ? (
                            <div className="px-5 py-6 text-center text-xs text-[#526055]">
                                Belum ada catatan aktivitas yang terekam.
                            </div>
                        ) : (
                            <ul className="divide-y divide-[#DCE2DA]">
                                {recentLogs.map((log) => (
                                    <li key={log.id} className="px-5 py-3">
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="font-mono text-xs font-semibold text-[#182019]">
                                                {log.action}
                                            </span>
                                            <span className="rounded bg-[#EEF2ED] px-1.5 py-0.5 text-[11px] font-medium uppercase text-[#526055]">
                                                {log.actor_role}
                                            </span>
                                        </div>
                                        <div className="mt-1 font-mono text-[11px] text-[#526055]">
                                            {log.target_type} • {log.created_at}
                                        </div>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                </div>
            </div>
        </StaffLayout>
    );
}
