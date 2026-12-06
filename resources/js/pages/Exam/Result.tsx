import { Head, Link, usePage } from '@inertiajs/react';
import { ArrowLeft, CheckCircle2 } from 'lucide-react';

import { SchoolLogo } from '@/components/SchoolLogo';
import type { SharedPageProps } from '@/types';

interface ResultRow {
    id: string;
    bank_code: string;
    total_score: number;
    pg_correct: number;
    pg_wrong: number;
    unanswered_count: number;
}

interface ResultProps {
    schedule: {
        id: string;
        alias: string;
        view_result: boolean;
    };
    student: {
        name: string;
        exam_number: string;
    };
    finishMessage: string;
    results: ResultRow[];
}

export default function ExamResultPage({ schedule, student, finishMessage, results }: ResultProps) {
    const { props } = usePage<SharedPageProps>();

    return (
        <div className="min-h-[100dvh] bg-[#F7F8F6] px-4 py-10 text-[#182019]">
            <Head title={`Ujian Selesai — ${schedule.alias}`} />

            <main className="mx-auto max-w-2xl rounded-xl border border-[#DCE2DA] bg-white p-7">
                <div className="flex items-center gap-3 border-b border-[#DCE2DA] pb-5">
                    <SchoolLogo
                        logoPath={props.school.logo_path}
                        schoolName={props.school.school_name}
                        size="md"
                        variant="on-light"
                    />
                    <div>
                        <div className="text-sm font-bold text-[#182019]">{props.school.school_name}</div>
                        <div className="font-mono text-xs text-[#526055]">
                            {student.name} • {student.exam_number}
                        </div>
                    </div>
                </div>

                <div className="my-6 text-center">
                    <div className="mx-auto flex h-12 w-12 items-center justify-center rounded-full bg-[#EAF4E7] text-[#54A042]">
                        <CheckCircle2 className="h-6 w-6" strokeWidth={2} />
                    </div>
                    <h1 className="mt-3 text-xl font-bold text-[#182019]">Ujian {schedule.alias} Selesai</h1>
                    <p className="mx-auto mt-2 max-w-lg text-sm leading-relaxed text-[#526055]">{finishMessage}</p>
                </div>

                {schedule.view_result && results.length > 0 && (
                    <div className="mb-6 space-y-3">
                        {results.map((r) => (
                            <div
                                key={r.id}
                                className="flex items-center justify-between rounded-xl border border-[#CFE3C9] bg-[#EAF4E7] px-5 py-4"
                            >
                                <div>
                                    <div className="font-mono text-xs font-semibold text-[#2E6B20]">{r.bank_code}</div>
                                    <div className="mt-0.5 text-xs text-[#526055]">
                                        Benar PG: {r.pg_correct} • Kosong: {r.unanswered_count}
                                    </div>
                                </div>
                                <div className="text-right">
                                    <div className="text-[11px] font-semibold uppercase text-[#2E6B20]">Skor Total</div>
                                    <div className="font-mono text-2xl font-bold text-[#182019]">
                                        {r.total_score.toFixed(2)}
                                    </div>
                                </div>
                            </div>
                        ))}
                    </div>
                )}

                <div className="flex justify-center">
                    <Link
                        href="/exam"
                        className="inline-flex h-10 items-center gap-1.5 rounded-lg bg-[#54A042] px-5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                    >
                        <ArrowLeft className="h-4 w-4" strokeWidth={1.75} />
                        Kembali ke Portal Peserta
                    </Link>
                </div>
            </main>
        </div>
    );
}
