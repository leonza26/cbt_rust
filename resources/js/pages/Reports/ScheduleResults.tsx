import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft, FileSpreadsheet, FileText, Search } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { StaffLayout } from '@/layouts/StaffLayout';

interface ScheduleBankLink {
    id: string;
    code: string;
    subject_name: string;
    capaian_excel_url: string;
}

interface ScheduleResultRow {
    id: string;
    exam_number: string;
    student_name: string;
    department_name: string;
    bank_id: string;
    bank_code: string;
    pg_correct: number;
    pg_wrong: number;
    pg_complex_correct: number;
    pg_complex_wrong: number;
    listening_correct: number;
    listening_wrong: number;
    short_answer_correct: number;
    short_answer_wrong: number;
    matching_correct: number;
    matching_wrong: number;
    ordering_correct: number;
    ordering_wrong: number;
    true_false_correct: number;
    true_false_wrong: number;
    essay_score: number;
    argument_score: number;
    unanswered_count: number;
    total_score: number;
}

interface ScheduleResultsProps {
    schedule: {
        id: string;
        alias: string;
        event_name: string | null;
        exam_date: string;
        start_time: string;
        active_session: number;
    };
    banks: ScheduleBankLink[];
    rows: ScheduleResultRow[];
    summary: {
        count: number;
        average: number;
        highest: number;
        lowest: number;
    };
    exports: {
        results_excel_url: string;
        absensi_pdf_url: string | null;
    };
    filters: {
        question_bank_id: string | null;
        q: string;
    };
}

export default function ScheduleResults({ schedule, banks, rows, summary, exports, filters }: ScheduleResultsProps) {
    const [searchText, setSearchText] = useState(filters.q);
    const [selectedBank, setSelectedBank] = useState(filters.question_bank_id ?? '');

    function applyFilter(nextBank = selectedBank, nextQ = searchText) {
        router.get(
            `/reports/schedules/${schedule.id}`,
            {
                question_bank_id: nextBank || undefined,
                q: nextQ || undefined,
            },
            { preserveState: true, replace: true },
        );
    }

    function handleSearch(e: FormEvent) {
        e.preventDefault();
        applyFilter(selectedBank, searchText);
    }

    return (
        <StaffLayout
            title={`Hasil — ${schedule.alias}`}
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
            <Head title={`Hasil ${schedule.alias} — DiniyahCBT`} />

            <div className="mb-5 grid grid-cols-2 gap-4 sm:grid-cols-4">
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#526055]">Peserta Dinilai</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#182019]">{summary.count}</div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#526055]">Rata-rata Skor</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#2E6B20]">
                        {summary.average.toFixed(2)}
                    </div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#526055]">Skor Tertinggi</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#182019]">
                        {summary.highest.toFixed(2)}
                    </div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#526055]">Skor Terendah</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#526055]">
                        {summary.lowest.toFixed(2)}
                    </div>
                </div>
            </div>

            <div className="mb-4 flex flex-col gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4 lg:flex-row lg:items-center lg:justify-between">
                <div className="flex flex-wrap items-center gap-2">
                    <a
                        href={exports.results_excel_url}
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                    >
                        <FileSpreadsheet className="h-4 w-4" strokeWidth={1.75} />
                        Unduh Excel Hasil (5m)
                    </a>
                    {exports.absensi_pdf_url && (
                        <a
                            href={exports.absensi_pdf_url}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                        >
                            <FileText className="h-4 w-4 text-[#C82828]" strokeWidth={1.75} />
                            Unduh PDF Absensi (5m)
                        </a>
                    )}
                    {banks.map((b) => (
                        <a
                            key={b.id}
                            href={b.capaian_excel_url}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                        >
                            <FileSpreadsheet className="h-3.5 w-3.5 text-[#54A042]" strokeWidth={1.75} />
                            Capaian {b.code}
                        </a>
                    ))}
                </div>

                <form onSubmit={handleSearch} className="flex flex-wrap items-center gap-2">
                    {banks.length > 1 && (
                        <select
                            value={selectedBank}
                            onChange={(e) => {
                                setSelectedBank(e.target.value);
                                applyFilter(e.target.value, searchText);
                            }}
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs text-[#182019]"
                        >
                            <option value="">Semua Bank Soal</option>
                            {banks.map((b) => (
                                <option key={b.id} value={b.id}>
                                    {b.code} — {b.subject_name}
                                </option>
                            ))}
                        </select>
                    )}
                    <div className="relative">
                        <Search
                            className="pointer-events-none absolute left-2.5 top-2.5 h-4 w-4 text-[#526055]"
                            strokeWidth={1.75}
                        />
                        <input
                            type="text"
                            value={searchText}
                            onChange={(e) => setSearchText(e.target.value)}
                            placeholder="Cari nomor ujian / nama..."
                            className="h-9 w-52 rounded-lg border border-[#DCE2DA] bg-white pl-8 pr-3 text-xs text-[#182019]"
                        />
                    </div>
                    <button
                        type="submit"
                        className="h-9 rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] px-3.5 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                    >
                        Cari
                    </button>
                </form>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                {rows.length === 0 ? (
                    <div className="px-5 py-12 text-center text-sm text-[#526055]">
                        Belum ada data hasil ujian pada jadwal ini.
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-xs">
                            <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-4 py-3">Peserta</th>
                                    <th className="px-3 py-3">Bank</th>
                                    <th className="px-2 py-3 text-center">PG</th>
                                    <th className="px-2 py-3 text-center">PGK</th>
                                    <th className="px-2 py-3 text-center">List.</th>
                                    <th className="px-2 py-3 text-center">Isian</th>
                                    <th className="px-2 py-3 text-center">Jodoh</th>
                                    <th className="px-2 py-3 text-center">Urut</th>
                                    <th className="px-2 py-3 text-center">B/S</th>
                                    <th className="px-3 py-3 text-right">Esai</th>
                                    <th className="px-3 py-3 text-right">Arg.</th>
                                    <th className="px-3 py-3 text-right">Kosong</th>
                                    <th className="px-4 py-3 text-right">Nilai Akhir</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA] font-mono tabular-nums">
                                {rows.map((r) => (
                                    <tr key={r.id} className="hover:bg-[#F7F8F6]/70">
                                        <td className="px-4 py-2.5 font-sans">
                                            <div className="font-mono font-bold text-[#2E6B20]">{r.exam_number}</div>
                                            <div className="font-semibold text-[#182019]">{r.student_name}</div>
                                            <div className="text-[11px] text-[#526055]">{r.department_name}</div>
                                        </td>
                                        <td className="px-3 py-2.5 text-[#526055]">{r.bank_code}</td>
                                        <td className="px-2 py-2.5 text-center">
                                            {r.pg_correct}/{r.pg_wrong}
                                        </td>
                                        <td className="px-2 py-2.5 text-center">
                                            {r.pg_complex_correct}/{r.pg_complex_wrong}
                                        </td>
                                        <td className="px-2 py-2.5 text-center">
                                            {r.listening_correct}/{r.listening_wrong}
                                        </td>
                                        <td className="px-2 py-2.5 text-center">
                                            {r.short_answer_correct}/{r.short_answer_wrong}
                                        </td>
                                        <td className="px-2 py-2.5 text-center">
                                            {r.matching_correct}/{r.matching_wrong}
                                        </td>
                                        <td className="px-2 py-2.5 text-center">
                                            {r.ordering_correct}/{r.ordering_wrong}
                                        </td>
                                        <td className="px-2 py-2.5 text-center">
                                            {r.true_false_correct}/{r.true_false_wrong}
                                        </td>
                                        <td className="px-3 py-2.5 text-right">{r.essay_score.toFixed(2)}</td>
                                        <td className="px-3 py-2.5 text-right">{r.argument_score.toFixed(2)}</td>
                                        <td className="px-3 py-2.5 text-right text-[#526055]">{r.unanswered_count}</td>
                                        <td className="px-4 py-2.5 text-right text-sm font-bold text-[#182019]">
                                            {r.total_score.toFixed(2)}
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
