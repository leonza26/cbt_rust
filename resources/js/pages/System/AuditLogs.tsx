import { Head, router } from '@inertiajs/react';
import { Search } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { Pagination } from '@/components/Pagination';
import { StatusBadge, type BadgeTone } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { Paginator } from '@/types';

interface AuditLogRow {
    id: number;
    actor_name: string;
    actor_role: string;
    action: string;
    target_type: string;
    target_id: string | null;
    metadata: Record<string, unknown> | null;
    ip_address: string | null;
    created_at: string;
}

interface AuditLogsProps {
    logs: Paginator<AuditLogRow>;
    filters: {
        q: string;
        role: string;
        action: string;
    };
}

function roleTone(role: string): BadgeTone {
    switch (role) {
        case 'admin':
            return 'emerald';
        case 'proktor':
            return 'blue';
        case 'guru':
            return 'amber';
        case 'peserta':
            return 'neutral';
        default:
            return 'neutral';
    }
}

export default function SystemAuditLogs({ logs, filters }: AuditLogsProps) {
    const [q, setQ] = useState(filters.q);
    const [role, setRole] = useState(filters.role);

    function applyFilters(nextRole = role, nextQ = q) {
        router.get(
            '/system/audit-logs',
            {
                q: nextQ || undefined,
                role: nextRole === 'all' ? undefined : nextRole,
            },
            { preserveState: true, replace: true },
        );
    }

    function handleSearch(e: FormEvent) {
        e.preventDefault();
        applyFilters(role, q);
    }

    return (
        <StaffLayout title="Audit Log Aktivitas">
            <Head title="Audit Log — DiniyahCBT" />

            <form
                onSubmit={handleSearch}
                className="mb-4 flex flex-wrap items-center gap-2.5 rounded-xl border border-[#DCE2DA] bg-white p-3.5"
            >
                <div className="relative min-w-[240px] flex-1">
                    <Search
                        className="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-[#526055]"
                        strokeWidth={1.75}
                    />
                    <input
                        type="text"
                        value={q}
                        onChange={(e) => setQ(e.target.value)}
                        placeholder="Cari kode aksi, target tabel, target ID, atau IP..."
                        className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white pl-9 pr-3 text-xs text-[#182019] focus:border-[#54A042] focus:outline-none"
                    />
                </div>
                <select
                    value={role}
                    onChange={(e) => {
                        setRole(e.target.value);
                        applyFilters(e.target.value, q);
                    }}
                    className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs text-[#182019]"
                >
                    <option value="all">Semua Peran Aktor</option>
                    <option value="admin">Admin</option>
                    <option value="proktor">Proktor</option>
                    <option value="guru">Guru</option>
                    <option value="peserta">Peserta</option>
                    <option value="system">Sistem CLI</option>
                </select>
                <button
                    type="submit"
                    className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                >
                    Filter
                </button>
            </form>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                {logs.data.length === 0 ? (
                    <div className="px-5 py-12 text-center text-sm text-[#526055]">
                        Tidak ada entri audit log yang cocok dengan filter.
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-xs">
                            <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-4 py-3">Waktu</th>
                                    <th className="px-4 py-3">Aktor</th>
                                    <th className="px-4 py-3">Aksi &amp; Target</th>
                                    <th className="px-4 py-3">Metadata</th>
                                    <th className="px-4 py-3 text-right">IP</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {logs.data.map((log) => (
                                    <tr key={log.id} className="align-top hover:bg-[#F7F8F6]/70">
                                        <td className="whitespace-nowrap px-4 py-3 font-mono text-[11px] text-[#526055]">
                                            {log.created_at}
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="font-semibold text-[#182019]">{log.actor_name}</div>
                                            <div className="mt-1">
                                                <StatusBadge tone={roleTone(log.actor_role)}>
                                                    {log.actor_role}
                                                </StatusBadge>
                                            </div>
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="font-mono font-bold text-[#2E6B20]">{log.action}</div>
                                            <div className="mt-0.5 font-mono text-[11px] text-[#526055]">
                                                {log.target_type}
                                                {log.target_id ? ` • ${log.target_id}` : ''}
                                            </div>
                                        </td>
                                        <td className="max-w-md px-4 py-3">
                                            {log.metadata ? (
                                                <pre className="max-h-24 overflow-auto rounded bg-[#F7F8F6] p-2 font-mono text-[11px] text-[#526055]">
                                                    {JSON.stringify(log.metadata)}
                                                </pre>
                                            ) : (
                                                <span className="text-[#526055]">-</span>
                                            )}
                                        </td>
                                        <td className="whitespace-nowrap px-4 py-3 text-right font-mono text-[11px] text-[#526055]">
                                            {log.ip_address ?? '-'}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}

                <Pagination paginator={logs} />
            </div>
        </StaffLayout>
    );
}
