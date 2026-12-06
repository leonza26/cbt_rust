import { Head, Link, router, usePage } from '@inertiajs/react';
import { CalendarClock, Clock, KeyRound, LogOut, Play, ShieldAlert, ShieldCheck } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { Modal } from '@/components/Modal';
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

interface EligibleSchedule {
    id: string;
    alias: string;
    event_name: string | null;
    subject_names: string[];
    exam_date: string;
    start_time: string;
    duration_minutes: number;
    require_token: boolean;
    seb_required: boolean;
    view_result: boolean;
    active_session: number;
    exam_status: 'not_started' | 'standby' | 'progress' | 'finished';
    remaining_seconds: number;
    blocked_by_seb: boolean;
}

interface PortalProps {
    student: StudentRecord;
    welcomeMessage: string;
    schedules: EligibleSchedule[];
}

function readXsrfToken(): string {
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    if (match?.[1]) {
        return decodeURIComponent(match[1]);
    }
    return '';
}

export default function ExamPortal({ student, welcomeMessage, schedules }: PortalProps) {
    const { props } = usePage<SharedPageProps>();
    const [tokenModalTarget, setTokenModalTarget] = useState<EligibleSchedule | null>(null);
    const [tokenInput, setTokenInput] = useState('');
    const [startingId, setStartingId] = useState<string | null>(null);
    const [startError, setStartError] = useState<string | null>(null);

    function handleLogout() {
        router.post('/exam/logout');
    }

    async function startExam(schedule: EligibleSchedule, tokenValue?: string) {
        setStartingId(schedule.id);
        setStartError(null);

        try {
            const response = await fetch(`/api/exam/schedules/${schedule.id}/start`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': readXsrfToken(),
                },
                body: JSON.stringify({ token: tokenValue ?? null }),
            });

            const data = (await response.json().catch(() => null)) as {
                redirect_url?: string;
                message?: string;
                errors?: Record<string, string[] | string>;
            } | null;

            if (!response.ok) {
                const firstErr = data?.errors ? Object.values(data.errors).flat()[0] : undefined;
                throw new Error(firstErr ?? data?.message ?? `Gagal memulai ujian (${response.status}).`);
            }

            if (data?.redirect_url) {
                router.visit(data.redirect_url);
            }
        } catch (err) {
            setStartError(err instanceof Error ? err.message : 'Gagal menghubungi server ujian.');
        } finally {
            setStartingId(null);
        }
    }

    function handleLaunchClick(schedule: EligibleSchedule) {
        if (schedule.exam_status === 'progress' || schedule.exam_status === 'standby' || !schedule.require_token) {
            void startExam(schedule);
            return;
        }
        setTokenInput('');
        setStartError(null);
        setTokenModalTarget(schedule);
    }

    function submitTokenModal(event: FormEvent) {
        event.preventDefault();
        if (!tokenModalTarget) return;
        void startExam(tokenModalTarget, tokenInput);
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

                {startError && !tokenModalTarget && (
                    <div className="mt-4 rounded-xl border border-[#F8CACA] bg-[#FDECEC] px-4 py-3 text-xs font-medium text-[#961B1B]">
                        {startError}
                    </div>
                )}

                <section className="mt-6 space-y-3">
                    <h2 className="text-base font-bold text-[#182019]">Daftar Ujian Tersedia</h2>

                    {schedules.length === 0 ? (
                        <div className="rounded-xl border border-[#DCE2DA] bg-white p-8 text-center">
                            <div className="mx-auto flex h-11 w-11 items-center justify-center rounded-lg bg-[#EAF4E7] text-[#54A042]">
                                <CalendarClock className="h-5 w-5" strokeWidth={1.75} />
                            </div>
                            <h3 className="mt-4 text-sm font-semibold text-[#182019]">Belum Ada Jadwal Ujian Aktif</h3>
                            <p className="mx-auto mt-1 max-w-md text-xs text-[#526055]">
                                Pastikan sesi ujian Anda sesuai dan jadwal telah diaktifkan oleh proktor ruangan.
                            </p>
                        </div>
                    ) : (
                        schedules.map((sched) => (
                            <div
                                key={sched.id}
                                className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-[#DCE2DA] bg-white p-5"
                            >
                                <div className="space-y-1.5">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="font-mono text-xs font-bold text-[#2E6B20]">
                                            {sched.alias}
                                        </span>
                                        {sched.event_name && (
                                            <StatusBadge tone="neutral">{sched.event_name}</StatusBadge>
                                        )}
                                        {sched.exam_status === 'progress' && (
                                            <StatusBadge tone="amber">Sedang Berjalan</StatusBadge>
                                        )}
                                        {sched.exam_status === 'finished' && (
                                            <StatusBadge tone="blue">Selesai</StatusBadge>
                                        )}
                                    </div>
                                    <h3 className="text-base font-bold text-[#182019]">
                                        {sched.subject_names.join(', ')}
                                    </h3>
                                    <div className="flex flex-wrap items-center gap-4 text-xs text-[#526055]">
                                        <span className="inline-flex items-center gap-1 font-mono">
                                            <CalendarClock className="h-3.5 w-3.5" />
                                            {sched.exam_date} • {sched.start_time}
                                        </span>
                                        <span className="inline-flex items-center gap-1 font-mono">
                                            <Clock className="h-3.5 w-3.5" />
                                            {sched.duration_minutes} menit • Sesi {sched.active_session}
                                        </span>
                                        {sched.require_token && sched.exam_status === 'not_started' && (
                                            <span className="inline-flex items-center gap-1">
                                                <KeyRound className="h-3.5 w-3.5" />
                                                Memerlukan Token
                                            </span>
                                        )}
                                    </div>
                                </div>

                                <div>
                                    {sched.blocked_by_seb ? (
                                        <StatusBadge tone="crimson">
                                            <ShieldAlert className="h-3.5 w-3.5" />
                                            Wajib ExamBrowser / SEB
                                        </StatusBadge>
                                    ) : sched.exam_status === 'finished' ? (
                                        sched.view_result ? (
                                            <Link
                                                href={`/exam/schedules/${sched.id}/result`}
                                                className="inline-flex h-10 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-4 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                                            >
                                                Lihat Nilai
                                            </Link>
                                        ) : (
                                            <StatusBadge tone="blue">Sudah Dikumpulkan</StatusBadge>
                                        )
                                    ) : (
                                        <button
                                            type="button"
                                            disabled={startingId === sched.id}
                                            onClick={() => handleLaunchClick(sched)}
                                            className="inline-flex h-10 items-center gap-1.5 rounded-lg bg-[#54A042] px-5 text-xs font-semibold text-white transition hover:bg-[#3F7F30] disabled:opacity-60"
                                        >
                                            <Play className="h-3.5 w-3.5" strokeWidth={2} />
                                            {startingId === sched.id
                                                ? 'Menyiapkan...'
                                                : sched.exam_status === 'progress' || sched.exam_status === 'standby'
                                                  ? 'Lanjutkan Ujian'
                                                  : 'Mulai Ujian'}
                                        </button>
                                    )}
                                </div>
                            </div>
                        ))
                    )}
                </section>
            </main>

            <Modal
                open={tokenModalTarget !== null}
                onClose={() => setTokenModalTarget(null)}
                title={`Masukkan Token — ${tokenModalTarget?.alias ?? ''}`}
                subtitle="Minta kode token 6 karakter dari proktor ruangan Anda."
                maxWidthClass="max-w-sm"
            >
                <form onSubmit={submitTokenModal} className="space-y-4">
                    <input
                        type="text"
                        value={tokenInput}
                        onChange={(e) => setTokenInput(e.target.value.toUpperCase())}
                        placeholder="XXXXXX"
                        maxLength={12}
                        autoFocus
                        className="h-12 w-full rounded-lg border border-[#DCE2DA] text-center font-mono text-xl font-bold tracking-[0.25em] uppercase focus:border-[#54A042] focus:outline-none"
                        required
                    />
                    {startError && <p className="text-xs font-medium text-[#C82828]">{startError}</p>}
                    <div className="flex justify-end gap-2">
                        <button
                            type="button"
                            onClick={() => setTokenModalTarget(null)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-4 text-xs font-semibold"
                        >
                            Batal
                        </button>
                        <button
                            type="submit"
                            disabled={startingId !== null || !tokenInput.trim()}
                            className="h-9 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            {startingId ? 'Memvalidasi...' : 'Verifikasi & Mulai'}
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    );
}
