import { Head, Link } from '@inertiajs/react';
import { ArrowLeft, FileSpreadsheet, FileText } from 'lucide-react';

import { StaffLayout } from '@/layouts/StaffLayout';

interface LedgerColumn {
    schedule_id: string;
    label: string;
}

interface LedgerRow {
    exam_number: string;
    student_name: string;
    department_name: string;
    scores: (number | null)[];
    average_score: number;
}

interface EventLedgerProps {
    event: {
        id: string;
        name: string;
    };
    columns: LedgerColumn[];
    rows: LedgerRow[];
    exports: {
        ledger_excel_url: string;
        berita_acara_pdf_url: string | null;
    };
}

export default function EventLedger({ event, columns, rows, exports }: EventLedgerProps) {
    return (
        <StaffLayout
            title={`Ledger Event — ${event.name}`}
            actions={
                <Link
                    href="/reports"
                    className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                >
                    <ArrowLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                    Pusat Laporan
                </Link>
            }
        >
            <Head title={`Ledger ${event.name} — DiniyahCBT`} />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <div>
                    <h2 className="text-sm font-bold text-[#182019]">{event.name}</h2>
                    <p className="text-xs text-[#526055]">
                        Rekapitulasi nilai gabungan {columns.length} jadwal ujian untuk {rows.length} peserta.
                    </p>
                </div>
                <div className="flex flex-wrap gap-2">
                    <a
                        href={exports.ledger_excel_url}
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                    >
                        <FileSpreadsheet className="h-4 w-4" strokeWidth={1.75} />
                        Unduh Excel Ledger (5m)
                    </a>
                    {exports.berita_acara_pdf_url && (
                        <a
                            href={exports.berita_acara_pdf_url}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                        >
                            <FileText className="h-4 w-4 text-[#C82828]" strokeWidth={1.75} />
                            Unduh PDF Berita Acara (5m)
                        </a>
                    )}
                </div>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                {rows.length === 0 ? (
                    <div className="px-5 py-12 text-center text-sm text-[#526055]">
                        Belum ada nilai peserta pada event ini.
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-xs">
                            <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-4 py-3">No. Ujian &amp; Nama</th>
                                    <th className="px-3 py-3">Jurusan</th>
                                    {columns.map((col) => (
                                        <th key={col.schedule_id} className="px-3 py-3 text-right">
                                            {col.label}
                                        </th>
                                    ))}
                                    <th className="px-4 py-3 text-right">Rata-rata</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {rows.map((r) => (
                                    <tr key={r.exam_number} className="hover:bg-[#F7F8F6]/70">
                                        <td className="px-4 py-2.5">
                                            <div className="font-mono font-bold text-[#2E6B20]">{r.exam_number}</div>
                                            <div className="font-semibold text-[#182019]">{r.student_name}</div>
                                        </td>
                                        <td className="px-3 py-2.5 text-[#526055]">{r.department_name}</td>
                                        {r.scores.map((sc, idx) => (
                                            <td
                                                key={`${r.exam_number}-${idx}`}
                                                className="px-3 py-2.5 text-right font-mono tabular-nums text-[#182019]"
                                            >
                                                {sc !== null ? sc.toFixed(2) : '-'}
                                            </td>
                                        ))}
                                        <td className="px-4 py-2.5 text-right font-mono text-sm font-bold tabular-nums text-[#2E6B20]">
                                            {r.average_score.toFixed(2)}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
        </StaffLayout>
    );
}
