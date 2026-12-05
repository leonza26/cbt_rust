import { Head, router, usePage } from '@inertiajs/react';
import { CalendarClock, LogOut, ShieldCheck } from 'lucide-react';

import { SchoolLogo } from '@/components/SchoolLogo';
import { StatusBadge } from '@/components/StatusBadge';
import type { SharedPageProps } from '@/types';

interface StudentRecord {
    id: string;
    exam_number: string;
    name: string;
    session_number: number;
    religion?: { id: string; name: string };
    department?: { id: string; code: string; name: string };
}

interface PortalProps {
    student: StudentRecord;
    welcomeMessage: string;
}

export default function ExamPortal({ student, welcomeMessage }: PortalProps) {
    const { props } = usePage<SharedPageProps>();

    function handleLogout() {
        router.post('/exam/logout');
    }

    return (
        <div className="min-h-[100dvh] bg-[#F7F8F6] text-[#182019]">
            <Head title={`Portal Peserta — ${props.appName}`} />

            <header className="sticky top-0 z-20 flex h-16 items-center justify-between border-b border-[#DCE2DA] bg-white px-4 sm:px-6">
                <div className="flex min-w-0 items-center gap-3">
                    <SchoolLogo
                        logoPath={props.school.logo_path}
                        schoolName={props.school.school_name}
                        size="sm"
                        variant="on-light"
                    />
                    <div className="min-w-0">
                        <div className="truncate text-sm font-bold text-[#182019]">{props.school.school_name}</div>
                        <div className="text-xs text-[#526055]">{props.appName} • Ruang Peserta</div>
                    </div>
                </div>

                <div className="flex items-center gap-3">
                    <div className="hidden text-right sm:block">
                        <div className="text-sm font-semibold text-[#182019]">{student.name}</div>
                        <div className="font-mono text-xs text-[#526055]">
                            {student.exam_number} • Sesi {student.session_number}
                        </div>
                    </div>
                    <button
                        type="button"
                        onClick={handleLogout}
                        className="inline-flex min-h-[38px] items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 py-1.5 text-xs font-semibold text-[#182019] transition hover:bg-[#EEF2ED]"
                    >
                        <LogOut className="h-3.5 w-3.5" strokeWidth={1.75} />
                        <span>Keluar</span>
                    </button>
                </div>
            </header>

            <main className="mx-auto max-w-4xl px-4 py-8 sm:px-6">
                <section className="rounded-xl border border-[#DCE2DA] bg-white p-6">
                    <div className="flex flex-wrap items-start justify-between gap-4 border-b border-[#DCE2DA] pb-5">
                        <div>
                            <h1 className="text-xl font-bold tracking-tight text-[#182019]">
                                Selamat Datang, {student.name}
                            </h1>
                            <p className="mt-1.5 max-w-[68ch] text-sm leading-relaxed text-[#526055]">
                                {welcomeMessage}
                            </p>
                        </div>
                        <StatusBadge tone="emerald">
                            <ShieldCheck className="h-3.5 w-3.5" strokeWidth={1.75} />
                            <span>Akun Terverifikasi</span>
                        </StatusBadge>
                    </div>

                    <dl className="mt-5 grid grid-cols-2 gap-4 text-sm sm:grid-cols-4">
                        <div>
                            <dt className="text-xs text-[#526055]">Nomor Ujian</dt>
                            <dd className="mt-0.5 font-mono font-semibold text-[#182019]">{student.exam_number}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-[#526055]">Sesi Aktif</dt>
                            <dd className="mt-0.5 font-mono font-semibold text-[#182019]">
                                Sesi {student.session_number}
                            </dd>
                        </div>
                        <div>
                            <dt className="text-xs text-[#526055]">Jurusan</dt>
                            <dd className="mt-0.5 font-semibold text-[#182019]">{student.department?.name ?? '-'}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-[#526055]">Agama</dt>
                            <dd className="mt-0.5 font-semibold text-[#182019]">{student.religion?.name ?? '-'}</dd>
                        </div>
                    </dl>
                </section>

                <section className="mt-6 rounded-xl border border-[#DCE2DA] bg-white p-8 text-center">
                    <div className="mx-auto flex h-11 w-11 items-center justify-center rounded-lg bg-[#EAF4E7] text-[#54A042]">
                        <CalendarClock className="h-5 w-5" strokeWidth={1.75} />
                    </div>
                    <h2 className="mt-4 text-base font-semibold text-[#182019]">Daftar Ujian Aktif Hari Ini</h2>
                    <p className="mx-auto mt-1 max-w-md text-sm text-[#526055]">
                        Belum ada jadwal ujian yang diaktifkan untuk sesi Anda. Layar pengerjaan soal penuh beserta
                        penyimpanan otomatis luring akan tersedia pada tahap pelaksanaan ujian.
                    </p>
                </section>
            </main>
        </div>
    );
}
