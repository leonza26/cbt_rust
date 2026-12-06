import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';

import { RichQuestionRenderer } from '@/components/RichQuestionRenderer';
import { StatusBadge, type BadgeTone } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface ItemAnalysisRow {
    number: number;
    question_id: string;
    question_type: number;
    question_type_label: string;
    is_rtl: boolean;
    prompt_preview: string;
    prompt_html: string;
    answered_count: number;
    correct_count: number;
    wrong_count: number;
    unanswered_count: number;
    total_attempts: number;
    pass_rate: number;
    difficulty: string;
    avg_subjective_score: number | null;
}

interface ItemAnalysisProps {
    bank: {
        id: string;
        code: string;
        subject_name: string;
    };
    schedules: { id: string; alias: string }[];
    items: ItemAnalysisRow[];
    summary: {
        total_questions: number;
        mudah: number;
        sedang: number;
        sukar: number;
    };
    filters: {
        schedule_id: string | null;
    };
}

function difficultyTone(label: string): BadgeTone {
    switch (label) {
        case 'Mudah':
            return 'emerald';
        case 'Sedang':
            return 'amber';
        case 'Sukar':
            return 'crimson';
        case 'Subjektif':
            return 'blue';
        default:
            return 'neutral';
    }
}

export default function ItemAnalysis({ bank, schedules, items, summary, filters }: ItemAnalysisProps) {
    function handleScheduleChange(scheduleId: string) {
        router.get(
            `/reports/question-banks/${bank.id}/analysis`,
            { schedule_id: scheduleId || undefined },
            { preserveState: true, replace: true },
        );
    }

    return (
        <StaffLayout
            title={`Analisis Butir — ${bank.code}`}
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
            <Head title={`Analisis ${bank.code} — DiniyahCBT`} />

            <div className="mb-5 grid grid-cols-2 gap-4 sm:grid-cols-4">
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#526055]">Total Butir Soal</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#182019]">
                        {summary.total_questions}
                    </div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#2E6B20]">Mudah (&gt; 70% benar)</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#2E6B20]">{summary.mudah}</div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#92400E]">Sedang (30% – 70%)</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#92400E]">
                        {summary.sedang}
                    </div>
                </div>
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="text-xs text-[#961B1B]">Sukar (&lt; 30% benar)</div>
                    <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-[#961B1B]">{summary.sukar}</div>
                </div>
            </div>

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <div>
                    <div className="font-mono text-xs font-bold text-[#2E6B20]">{bank.code}</div>
                    <div className="text-sm font-bold text-[#182019]">{bank.subject_name}</div>
                </div>
                {schedules.length > 0 && (
                    <div className="flex items-center gap-2">
                        <label className="text-xs font-semibold text-[#526055]">Filter Jadwal:</label>
                        <select
                            value={filters.schedule_id ?? ''}
                            onChange={(e) => handleScheduleChange(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs text-[#182019]"
                        >
                            <option value="">Gabungan Semua Jadwal</option>
                            {schedules.map((s) => (
                                <option key={s.id} value={s.id}>
                                    {s.alias}
                                </option>
                            ))}
                        </select>
                    </div>
                )}
            </div>

            <div className="overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                {items.length === 0 ? (
                    <div className="px-5 py-12 text-center text-sm text-[#526055]">
                        Belum ada butir soal di bank ini.
                    </div>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-xs">
                            <thead className="border-b border-[#DCE2DA] bg-[#F7F8F6] font-semibold uppercase tracking-wide text-[#526055]">
                                <tr>
                                    <th className="w-12 px-4 py-3 text-center">No</th>
                                    <th className="px-4 py-3">Tipe &amp; Cuplikan Butir Soal</th>
                                    <th className="px-3 py-3 text-right">Benar</th>
                                    <th className="px-3 py-3 text-right">Salah</th>
                                    <th className="px-3 py-3 text-right">Kosong</th>
                                    <th className="w-40 px-4 py-3">Ketuntasan</th>
                                    <th className="px-4 py-3 text-right">Tingkat Kesukaran</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-[#DCE2DA]">
                                {items.map((item) => (
                                    <tr key={item.question_id} className="align-top hover:bg-[#F7F8F6]/70">
                                        <td className="px-4 py-3 text-center font-mono font-bold text-[#526055]">
                                            {item.number}
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="mb-1 text-[11px] font-semibold text-[#2E6B20]">
                                                {item.question_type_label}
                                            </div>
                                            <RichQuestionRenderer
                                                html={item.prompt_html}
                                                isRtl={item.is_rtl}
                                                className="line-clamp-3 text-xs text-[#182019]"
                                            />
                                        </td>
                                        <td className="px-3 py-3 text-right font-mono font-semibold tabular-nums text-[#2E6B20]">
                                            {item.correct_count}
                                        </td>
                                        <td className="px-3 py-3 text-right font-mono tabular-nums text-[#C82828]">
                                            {item.wrong_count}
                                        </td>
                                        <td className="px-3 py-3 text-right font-mono tabular-nums text-[#526055]">
                                            {item.unanswered_count}
                                        </td>
                                        <td className="px-4 py-3">
                                            {item.difficulty === 'Subjektif' ? (
                                                <div className="font-mono text-xs text-[#526055]">
                                                    Rata poin:{' '}
                                                    {item.avg_subjective_score !== null
                                                        ? item.avg_subjective_score.toFixed(2)
                                                        : 'Belum dinilai'}
                                                </div>
                                            ) : (
                                                <div>
                                                    <div className="mb-1 font-mono font-bold tabular-nums text-[#182019]">
                                                        {item.pass_rate.toFixed(1)}%
                                                    </div>
                                                    <div className="h-2 w-full overflow-hidden rounded-full bg-[#EEF2ED]">
                                                        <div
                                                            className="h-full bg-[#54A042]"
                                                            style={{ width: `${Math.min(100, item.pass_rate)}%` }}
                                                        />
                                                    </div>
                                                </div>
                                            )}
                                        </td>
                                        <td className="px-4 py-3 text-right">
                                            <StatusBadge tone={difficultyTone(item.difficulty)}>
                                                {item.difficulty}
                                            </StatusBadge>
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
