import { Head, Link } from '@inertiajs/react';
import { CheckCircle2, ClipboardCheck, Clock, FileSpreadsheet } from 'lucide-react';

import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface GradingBankSummary {
    id: string;
    code: string;
    subject_name: string;
    author_name: string;
    essay_questions: number;
    argument_questions: number;
    total_answers: number;
    graded_answers: number;
    pending_answers: number;
    template_download_url: string;
}

interface GradingIndexProps {
    banks: GradingBankSummary[];
    summary: {
        total_banks: number;
        total_answers: number;
        pending_answers: number;
    };
}

export default function GradingIndex({ banks, summary }: GradingIndexProps) {
    return (
        <StaffLayout title="Koreksi Esai & Argumen">
            <Head title="Koreksi Esai & Argumen — DiniyahCBT" />

            <div className="mb-5 grid grid-cols-1 gap-4 sm:grid-cols-3">
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs font-medium text-[#526055]">Bank Soal Subjektif</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#182019]">
                        {summary.total_banks}
                    </div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs font-medium text-[#526055]">Total Jawaban Masuk</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#182019]">
                        {summary.total_answers}
                    </div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs font-medium text-[#526055]">Menunggu Koreksi</div>
                    <div className="mt-1 flex items-center gap-2 font-mono text-2xl font-bold tabular-nums text-[#182019]">
                        <span>{summary.pending_answers}</span>
                        {summary.pending_answers > 0 && <StatusBadge tone="amber">Perlu Nilai</StatusBadge>}
                    </div>
                </div>
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                <div className="border-b border-[#DCE2DA] px-5 py-3.5">
                    <h2 className="text-sm font-semibold text-[#182019]">Daftar Bank Soal untuk Dikoreksi</h2>
                    <p className="mt-0.5 text-xs text-[#526055]">
                        Guru hanya melihat bank soal yang menjadi kewenangan korektor atau penulis soalnya.
                    </p>
                </div>

                {banks.length === 0 ? (
                    <div className="px-5 py-12 text-center text-sm text-[#526055]">
                        Belum ada bank soal dengan butir Esai atau Setuju/Tidak + Argumen yang dapat dikoreksi.
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="px-5 py-3">Kode Bank &amp; Mapel</th>
                                    <th className="px-4 py-3">Butir Subjektif</th>
                                    <th className="px-4 py-3 text-right">Jawaban Masuk</th>
                                    <th className="px-4 py-3 text-right">Status Koreksi</th>
                                    <th className="px-5 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {banks.map((bank) => (
                                    <tr key={bank.id} className="hover:bg-[#F7F8F6]/70">
                                        <td className="px-5 py-3.5">
                                            <div className="font-mono text-xs font-bold text-[#2E6B20]">
                                                {bank.code}
                                            </div>
                                            <div className="font-semibold text-[#182019]">{bank.subject_name}</div>
                                            <div className="text-xs text-[#526055]">Penyusun: {bank.author_name}</div>
                                        </td>
                                        <td className="px-4 py-3.5 text-xs text-[#526055]">
                                            <div>Esai: {bank.essay_questions} soal</div>
                                            <div>Argumen: {bank.argument_questions} soal</div>
                                        </td>
                                        <td className="px-4 py-3.5 text-right font-mono font-semibold tabular-nums text-[#182019]">
                                            {bank.total_answers}
                                        </td>
                                        <td className="px-4 py-3.5 text-right">
                                            {bank.pending_answers === 0 ? (
                                                <StatusBadge tone="emerald">
                                                    <CheckCircle2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    Selesai ({bank.graded_answers})
                                                </StatusBadge>
                                            ) : (
                                                <StatusBadge tone="amber">
                                                    <Clock className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    Sisa {bank.pending_answers}
                                                </StatusBadge>
                                            )}
                                        </td>
                                        <td className="px-5 py-3.5 text-right">
                                            <div className="inline-flex flex-wrap justify-end gap-2">
                                                <a
                                                    href={bank.template_download_url}
                                                    className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                                >
                                                    <FileSpreadsheet
                                                        className="h-3.5 w-3.5 text-[#54A042]"
                                                        strokeWidth={1.75}
                                                    />
                                                    Template Excel
                                                </a>
                                                <Link
                                                    href={`/grading/banks/${bank.id}`}
                                                    className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-[#54A042] px-3 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                                >
                                                    <ClipboardCheck className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    Koreksi Online
                                                </Link>
                                            </div>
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
