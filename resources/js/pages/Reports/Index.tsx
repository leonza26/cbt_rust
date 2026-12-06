import { Head, Link } from '@inertiajs/react';
import { BarChart3, CalendarRange, FileSpreadsheet, FileText } from 'lucide-react';
import { useState } from 'react';

import { StaffLayout } from '@/layouts/StaffLayout';

interface ReportEventSummary {
    id: string;
    name: string;
    schedule_count: number;
    ledger_excel_url: string;
    berita_acara_pdf_url: string | null;
}

interface ReportScheduleSummary {
    id: string;
    alias: string;
    event_name: string | null;
    exam_date: string;
    start_time: string;
    active_session: number;
    results_excel_url: string;
    absensi_pdf_url: string | null;
}

interface ReportBankSummary {
    id: string;
    code: string;
    subject_name: string;
    total_questions: number;
}

interface ReportsIndexProps {
    events: ReportEventSummary[];
    schedules: ReportScheduleSummary[];
    banks: ReportBankSummary[];
    canPrintPdf: boolean;
}

export default function ReportsIndex({ events, schedules, banks, canPrintPdf }: ReportsIndexProps) {
    const [tab, setTab] = useState<'schedules' | 'events' | 'analysis'>('schedules');

    return (
        <StaffLayout title="Analisis & Laporan Ujian">
            <Head title="Analisis & Laporan — DiniyahCBT" />

            <div className="mb-5 flex flex-wrap gap-2 border-b border-[#DCE2DA] pb-3">
                <button
                    type="button"
                    onClick={() => setTab('schedules')}
                    className={`rounded-lg px-4 py-2 text-xs font-semibold transition ${
                        tab === 'schedules'
                            ? 'bg-[#54A042] text-white'
                            : 'border border-[#DCE2DA] bg-white text-[#182019] hover:bg-[#EEF2ED]'
                    }`}
                >
                    Hasil per Jadwal ({schedules.length})
                </button>
                <button
                    type="button"
                    onClick={() => setTab('events')}
                    className={`rounded-lg px-4 py-2 text-xs font-semibold transition ${
                        tab === 'events'
                            ? 'bg-[#54A042] text-white'
                            : 'border border-[#DCE2DA] bg-white text-[#182019] hover:bg-[#EEF2ED]'
                    }`}
                >
                    Ledger Event &amp; Berita Acara ({events.length})
                </button>
                <button
                    type="button"
                    onClick={() => setTab('analysis')}
                    className={`rounded-lg px-4 py-2 text-xs font-semibold transition ${
                        tab === 'analysis'
                            ? 'bg-[#54A042] text-white'
                            : 'border border-[#DCE2DA] bg-white text-[#182019] hover:bg-[#EEF2ED]'
                    }`}
                >
                    Analisis Butir Soal ({banks.length})
                </button>
            </div>

            {tab === 'schedules' && (
                <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                    <div className="border-b border-[#DCE2DA] px-5 py-3.5">
                        <h2 className="text-sm font-semibold text-[#182019]">Daftar Jadwal &amp; Ekspor Hasil</h2>
                        <p className="mt-0.5 text-xs text-[#526055]">
                            Seluruh tautan unduhan Excel dan PDF menggunakan Signed URL sementara (berlaku 5 menit).
                        </p>
                    </div>
                    {schedules.length === 0 ? (
                        <div className="px-5 py-10 text-center text-sm text-[#526055]">Belum ada jadwal ujian.</div>
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                    <tr>
                                        <th className="px-5 py-3">Jadwal &amp; Event</th>
                                        <th className="px-4 py-3">Waktu Pelaksanaan</th>
                                        <th className="px-5 py-3 text-right">Laporan &amp; Unduhan (Signed 5m)</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-[#DCE2DA]">
                                    {schedules.map((s) => (
                                        <tr key={s.id} className="hover:bg-[#F7F8F6]/70">
                                            <td className="px-5 py-3.5">
                                                <div className="font-semibold text-[#182019]">{s.alias}</div>
                                                <div className="text-xs text-[#526055]">
                                                    {s.event_name ?? 'Jadwal Mandiri'}
                                                </div>
                                            </td>
                                            <td className="px-4 py-3.5 font-mono text-xs text-[#526055]">
                                                {s.exam_date} • {s.start_time} (Sesi {s.active_session})
                                            </td>
                                            <td className="px-5 py-3.5 text-right">
                                                <div className="inline-flex flex-wrap justify-end gap-2">
                                                    <Link
                                                        href={`/reports/schedules/${s.id}`}
                                                        className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-[#54A042] px-3 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                                    >
                                                        <BarChart3 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                        Lihat Hasil
                                                    </Link>
                                                    <a
                                                        href={s.results_excel_url}
                                                        className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                    >
                                                        <FileSpreadsheet
                                                            className="h-3.5 w-3.5 text-[#54A042]"
                                                            strokeWidth={1.75}
                                                        />
                                                        Excel Hasil
                                                    </a>
                                                    {canPrintPdf && s.absensi_pdf_url && (
                                                        <a
                                                            href={s.absensi_pdf_url}
                                                            className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                        >
                                                            <FileText
                                                                className="h-3.5 w-3.5 text-[#C82828]"
                                                                strokeWidth={1.75}
                                                            />
                                                            PDF Absensi
                                                        </a>
                                                    )}
                                                </div>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </div>
            )}

            {tab === 'events' && (
                <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                    <div className="border-b border-[#DCE2DA] px-5 py-3.5">
                        <h2 className="text-sm font-semibold text-[#182019]">Ledger Nilai Event &amp; Berita Acara</h2>
                    </div>
                    {events.length === 0 ? (
                        <div className="px-5 py-10 text-center text-sm text-[#526055]">Belum ada event ujian.</div>
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                    <tr>
                                        <th className="px-5 py-3">Nama Event</th>
                                        <th className="px-4 py-3 text-right">Jumlah Jadwal</th>
                                        <th className="px-5 py-3 text-right">Aksi &amp; Unduhan</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-[#DCE2DA]">
                                    {events.map((ev) => (
                                        <tr key={ev.id} className="hover:bg-[#F7F8F6]/70">
                                            <td className="px-5 py-3.5 font-semibold text-[#182019]">
                                                <div className="flex items-center gap-2">
                                                    <CalendarRange
                                                        className="h-4 w-4 text-[#54A042]"
                                                        strokeWidth={1.75}
                                                    />
                                                    {ev.name}
                                                </div>
                                            </td>
                                            <td className="px-4 py-3.5 text-right font-mono tabular-nums text-[#526055]">
                                                {ev.schedule_count} jadwal
                                            </td>
                                            <td className="px-5 py-3.5 text-right">
                                                <div className="inline-flex flex-wrap justify-end gap-2">
                                                    <Link
                                                        href={`/reports/events/${ev.id}/ledger`}
                                                        className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-[#54A042] px-3 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                                    >
                                                        Buka Ledger
                                                    </Link>
                                                    <a
                                                        href={ev.ledger_excel_url}
                                                        className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                    >
                                                        <FileSpreadsheet
                                                            className="h-3.5 w-3.5 text-[#54A042]"
                                                            strokeWidth={1.75}
                                                        />
                                                        Excel Ledger
                                                    </a>
                                                    {canPrintPdf && ev.berita_acara_pdf_url && (
                                                        <a
                                                            href={ev.berita_acara_pdf_url}
                                                            className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                        >
                                                            <FileText
                                                                className="h-3.5 w-3.5 text-[#C82828]"
                                                                strokeWidth={1.75}
                                                            />
                                                            PDF Berita Acara
                                                        </a>
                                                    )}
                                                </div>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </div>
            )}

            {tab === 'analysis' && (
                <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                    <div className="border-b border-[#DCE2DA] px-5 py-3.5">
                        <h2 className="text-sm font-semibold text-[#182019]">
                            Analisis Butir Soal &amp; Tingkat Kesukaran
                        </h2>
                        <p className="mt-0.5 text-xs text-[#526055]">
                            Klasifikasi otomatis berdasarkan persentase benar: Mudah (&gt;70%), Sedang (30%–70%), Sukar
                            (&lt;30%).
                        </p>
                    </div>
                    {banks.length === 0 ? (
                        <div className="px-5 py-10 text-center text-sm text-[#526055]">Belum ada bank soal.</div>
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                    <tr>
                                        <th className="px-5 py-3">Kode Bank Soal</th>
                                        <th className="px-4 py-3">Mata Pelajaran</th>
                                        <th className="px-4 py-3 text-right">Jumlah Butir</th>
                                        <th className="px-5 py-3 text-right">Aksi</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-[#DCE2DA]">
                                    {banks.map((b) => (
                                        <tr key={b.id} className="hover:bg-[#F7F8F6]/70">
                                            <td className="px-5 py-3.5 font-mono text-xs font-bold text-[#2E6B20]">
                                                {b.code}
                                            </td>
                                            <td className="px-4 py-3.5 font-medium text-[#182019]">{b.subject_name}</td>
                                            <td className="px-4 py-3.5 text-right font-mono tabular-nums text-[#526055]">
                                                {b.total_questions} soal
                                            </td>
                                            <td className="px-5 py-3.5 text-right">
                                                <Link
                                                    href={`/reports/question-banks/${b.id}/analysis`}
                                                    className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-[#54A042] px-3 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                                >
                                                    <BarChart3 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    Analisis Butir
                                                </Link>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </div>
            )}
        </StaffLayout>
    );
}
