import { Head, Link, router, usePage } from '@inertiajs/react';
import { ArrowLeft, Printer } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { SchoolLogo } from '@/components/SchoolLogo';
import type { SharedPageProps } from '@/types';

interface CardItem {
    id: string;
    exam_number: string;
    name: string;
    session_number: number;
    department_name: string;
    group_name: string;
    card_password: string;
    qr_svg: string;
}

interface FilterOption {
    id: string;
    name: string;
}

interface StudentCardsProps {
    cards: CardItem[];
    departments: FilterOption[];
    groups: FilterOption[];
    filters: {
        session_number: number | null;
        department_id: string | null;
        group_id: string | null;
    };
}

export default function StudentCards({ cards, departments, groups, filters }: StudentCardsProps) {
    const { props } = usePage<SharedPageProps>();
    const [sessionFilter, setSessionFilter] = useState(filters.session_number ? String(filters.session_number) : '');
    const [deptFilter, setDeptFilter] = useState(filters.department_id ?? '');
    const [groupFilter, setGroupFilter] = useState(filters.group_id ?? '');

    function applyFilter(event: FormEvent) {
        event.preventDefault();
        router.get(
            '/students/cards',
            {
                session_number: sessionFilter || undefined,
                department_id: deptFilter || undefined,
                group_id: groupFilter || undefined,
            },
            { replace: true },
        );
    }

    return (
        <div className="min-h-[100dvh] bg-[#F7F8F6] text-[#182019] print:bg-white">
            <Head title={`Cetak Kartu Peserta — ${props.appName}`} />

            <header className="sticky top-0 z-20 border-b border-[#DCE2DA] bg-white px-4 py-3 print:hidden sm:px-6">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3">
                    <div className="flex items-center gap-3">
                        <Link
                            href="/students"
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                        >
                            <ArrowLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                            <span>Kembali</span>
                        </Link>
                        <div>
                            <h1 className="text-sm font-bold text-[#182019]">Cetak Kartu Peserta Ujian (Format A4)</h1>
                            <p className="text-xs text-[#526055]">
                                Menampilkan {cards.length} kartu peserta siap cetak.
                            </p>
                        </div>
                    </div>

                    <form onSubmit={applyFilter} className="flex flex-wrap items-center gap-2">
                        <select
                            value={sessionFilter}
                            onChange={(e) => setSessionFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-2.5 text-xs"
                        >
                            <option value="">Semua Sesi</option>
                            {[1, 2, 3, 4].map((n) => (
                                <option key={n} value={n}>
                                    Sesi {n}
                                </option>
                            ))}
                        </select>
                        <select
                            value={deptFilter}
                            onChange={(e) => setDeptFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-2.5 text-xs"
                        >
                            <option value="">Semua Jurusan</option>
                            {departments.map((d) => (
                                <option key={d.id} value={d.id}>
                                    {d.name}
                                </option>
                            ))}
                        </select>
                        <select
                            value={groupFilter}
                            onChange={(e) => setGroupFilter(e.target.value)}
                            className="h-9 rounded-lg border border-[#DCE2DA] px-2.5 text-xs"
                        >
                            <option value="">Semua Kelas</option>
                            {groups.map((g) => (
                                <option key={g.id} value={g.id}>
                                    {g.name}
                                </option>
                            ))}
                        </select>
                        <button
                            type="submit"
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                        >
                            Terapkan
                        </button>
                        <button
                            type="button"
                            onClick={() => window.print()}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-4 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                        >
                            <Printer className="h-3.5 w-3.5" strokeWidth={1.75} />
                            <span>Cetak / Simpan PDF</span>
                        </button>
                    </form>
                </div>
            </header>

            <main className="mx-auto max-w-[210mm] p-4 print:max-w-none print:p-0">
                {cards.length === 0 ? (
                    <div className="rounded-xl border border-[#DCE2DA] bg-white p-10 text-center text-sm text-[#526055]">
                        Tidak ada kartu peserta untuk kriteria filter yang dipilih.
                    </div>
                ) : (
                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 print:grid-cols-2 print:gap-3">
                        {cards.map((card) => (
                            <article
                                key={card.id}
                                className="break-inside-avoid overflow-hidden rounded-lg border border-[#182019]/30 bg-white print:rounded-none"
                            >
                                <div className="flex items-center gap-2.5 border-b border-[#54A042]/30 bg-[#54A042] px-3.5 py-2.5 text-white">
                                    <SchoolLogo
                                        logoPath={props.school.logo_path}
                                        schoolName={props.school.school_name}
                                        size="sm"
                                        variant="on-emerald"
                                    />
                                    <div className="min-w-0 flex-1 leading-tight">
                                        <div className="truncate text-[10px] font-semibold uppercase tracking-wide text-white/90">
                                            {props.school.letterhead_line_1 || props.appName}
                                        </div>
                                        <div className="truncate text-xs font-bold text-white">
                                            {props.school.letterhead_line_2 || props.school.school_name}
                                        </div>
                                        <div className="text-[10px] text-white/85">
                                            KARTU PESERTA UJIAN • {props.school.active_academic_year}
                                        </div>
                                    </div>
                                </div>

                                <div className="flex items-center justify-between gap-3 p-3.5">
                                    <dl className="min-w-0 flex-1 space-y-1.5 text-xs">
                                        <div>
                                            <dt className="text-[10px] font-semibold uppercase text-[#526055]">
                                                Nama Peserta
                                            </dt>
                                            <dd className="truncate font-bold text-[#182019]">{card.name}</dd>
                                        </div>
                                        <div className="grid grid-cols-2 gap-2">
                                            <div>
                                                <dt className="text-[10px] font-semibold uppercase text-[#526055]">
                                                    Kelas / Grup
                                                </dt>
                                                <dd className="truncate font-medium text-[#182019]">
                                                    {card.group_name}
                                                </dd>
                                            </div>
                                            <div>
                                                <dt className="text-[10px] font-semibold uppercase text-[#526055]">
                                                    Jurusan / Sesi
                                                </dt>
                                                <dd className="truncate font-medium text-[#182019]">
                                                    {card.department_name} (Sesi {card.session_number})
                                                </dd>
                                            </div>
                                        </div>
                                        <div className="grid grid-cols-2 gap-2 rounded-md border border-[#DCE2DA] bg-[#F7F8F6] px-2.5 py-1.5">
                                            <div>
                                                <dt className="text-[10px] font-semibold uppercase text-[#526055]">
                                                    Nomor Ujian
                                                </dt>
                                                <dd className="font-mono text-xs font-bold text-[#182019]">
                                                    {card.exam_number}
                                                </dd>
                                            </div>
                                            <div>
                                                <dt className="text-[10px] font-semibold uppercase text-[#526055]">
                                                    Kata Sandi / PIN
                                                </dt>
                                                <dd className="font-mono text-xs font-bold text-[#2E6B20]">
                                                    {card.card_password}
                                                </dd>
                                            </div>
                                        </div>
                                    </dl>

                                    <div
                                        className="shrink-0 overflow-hidden rounded border border-[#DCE2DA] bg-white p-1"
                                        aria-label={`QR ${card.exam_number}`}
                                        dangerouslySetInnerHTML={{ __html: card.qr_svg }}
                                    />
                                </div>
                            </article>
                        ))}
                    </div>
                )}
            </main>
        </div>
    );
}
