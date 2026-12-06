import { Head, Link } from '@inertiajs/react';
import { ArrowLeft, Printer } from 'lucide-react';

import { SchoolLogo } from '@/components/SchoolLogo';

interface AttendanceProps {
    schedule: {
        id: string;
        alias: string;
        event_name: string | null;
        exam_date: string;
        start_time: string;
        duration_minutes: number;
        active_session: number;
    };
    snapshot: {
        selected_session: number;
        counts: { total: number; finished: number; online: number; blocked: number; not_started: number };
        rows: {
            student_id: string;
            exam_number: string;
            name: string;
            department_name: string;
            live_status: string;
        }[];
    };
    profile: {
        school_name: string;
        letterhead_line_1: string | null;
        letterhead_line_2: string | null;
        address: string | null;
        logo_path: string | null;
    } | null;
    proctorName: string;
}

export default function ProktorAttendance({ schedule, snapshot, profile, proctorName }: AttendanceProps) {
    const presentCount = snapshot.counts.total - snapshot.counts.not_started;

    return (
        <div className="min-h-screen bg-[#EEF2ED] p-6 text-[#182019] print:bg-white print:p-0">
            <Head title={`Absensi & Berita Acara — ${schedule.alias}`} />

            <div className="mx-auto mb-4 flex max-w-4xl items-center justify-between print:hidden">
                <Link
                    href={`/proktor/monitor?schedule_id=${schedule.id}&session=${snapshot.selected_session}`}
                    className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#F7F8F6]"
                >
                    <ArrowLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                    Kembali ke Monitor
                </Link>
                <button
                    type="button"
                    onClick={() => window.print()}
                    className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                >
                    <Printer className="h-4 w-4" strokeWidth={1.75} />
                    Cetak Absensi A4
                </button>
            </div>

            <main className="mx-auto max-w-4xl rounded-xl border border-[#DCE2DA] bg-white p-8 print:max-w-none print:rounded-none print:border-0 print:p-4">
                <header className="flex items-center gap-4 border-b-2 border-[#182019] pb-4">
                    <SchoolLogo
                        logoPath={profile?.logo_path ?? null}
                        schoolName={profile?.school_name ?? 'DiniyahCBT'}
                        size="lg"
                        variant="on-light"
                    />
                    <div className="flex-1 text-center">
                        {profile?.letterhead_line_1 && (
                            <p className="text-xs font-semibold uppercase tracking-wide">{profile.letterhead_line_1}</p>
                        )}
                        <h1 className="text-lg font-bold uppercase">
                            {profile?.letterhead_line_2 ?? profile?.school_name ?? 'DiniyahCBT'}
                        </h1>
                        {profile?.address && <p className="text-xs text-[#526055]">{profile.address}</p>}
                    </div>
                </header>

                <div className="my-5 text-center">
                    <h2 className="text-base font-bold uppercase">Daftar Hadir &amp; Berita Acara Pelaksanaan Ujian</h2>
                    <p className="text-xs text-[#526055]">{schedule.event_name ?? 'Pelaksanaan Ujian CBT'}</p>
                </div>

                <dl className="mb-5 grid grid-cols-2 gap-x-6 gap-y-1.5 rounded-lg border border-[#DCE2DA] p-3 text-xs sm:grid-cols-4">
                    <div>
                        <dt className="text-[#526055]">Kode Jadwal</dt>
                        <dd className="font-mono font-bold">{schedule.alias}</dd>
                    </div>
                    <div>
                        <dt className="text-[#526055]">Tanggal &amp; Jam</dt>
                        <dd className="font-mono font-semibold">
                            {schedule.exam_date} • {schedule.start_time}
                        </dd>
                    </div>
                    <div>
                        <dt className="text-[#526055]">Sesi / Durasi</dt>
                        <dd className="font-mono font-semibold">
                            Sesi {snapshot.selected_session} ({schedule.duration_minutes} m)
                        </dd>
                    </div>
                    <div>
                        <dt className="text-[#526055]">Kehadiran</dt>
                        <dd className="font-mono font-semibold">
                            Hadir: {presentCount} / {snapshot.counts.total} peserta
                        </dd>
                    </div>
                </dl>

                <table className="w-full border-collapse text-xs">
                    <thead>
                        <tr className="bg-[#EEF2ED]">
                            <th className="w-10 border border-[#DCE2DA] px-2.5 py-2 text-center">No</th>
                            <th className="w-36 border border-[#DCE2DA] px-2.5 py-2 text-left">No. Ujian</th>
                            <th className="border border-[#DCE2DA] px-2.5 py-2 text-left">Nama Peserta</th>
                            <th className="border border-[#DCE2DA] px-2.5 py-2 text-left">Jurusan</th>
                            <th className="w-28 border border-[#DCE2DA] px-2.5 py-2 text-center">Status Sistem</th>
                            <th className="w-32 border border-[#DCE2DA] px-2.5 py-2 text-center">Paraf</th>
                        </tr>
                    </thead>
                    <tbody>
                        {snapshot.rows.map((row, idx) => (
                            <tr key={row.student_id}>
                                <td className="border border-[#DCE2DA] px-2.5 py-2 text-center font-mono">{idx + 1}</td>
                                <td className="border border-[#DCE2DA] px-2.5 py-2 font-mono font-semibold">
                                    {row.exam_number}
                                </td>
                                <td className="border border-[#DCE2DA] px-2.5 py-2">{row.name}</td>
                                <td className="border border-[#DCE2DA] px-2.5 py-2">{row.department_name}</td>
                                <td className="border border-[#DCE2DA] px-2.5 py-2 text-center capitalize">
                                    {row.live_status.replace('_', ' ')}
                                </td>
                                <td className="border border-[#DCE2DA] px-2.5 py-2" />
                            </tr>
                        ))}
                    </tbody>
                </table>

                <div className="mt-8 flex justify-end text-xs">
                    <div className="w-60 text-center">
                        <p>Proktor Ruangan,</p>
                        <div className="h-16" />
                        <p className="font-bold underline">{proctorName}</p>
                    </div>
                </div>
            </main>
        </div>
    );
}
