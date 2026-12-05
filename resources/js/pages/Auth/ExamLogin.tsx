import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { ArrowRight, Eye, EyeOff, KeyRound } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { AuthSplitLayout } from '@/components/AuthSplitLayout';
import type { SharedPageProps } from '@/types';

const EXAM_RULES = [
    'Pastikan nomor ujian dan sesi Anda sesuai dengan kartu peserta resmi.',
    'Dilarang berpindah tab atau menutup layar penuh selama ujian berlangsung.',
    'Jawaban tersimpan otomatis secara berkala dan aman meski koneksi terganggu sesaat.',
];

export default function ExamLogin() {
    const { props } = usePage<SharedPageProps>();
    const [showPassword, setShowPassword] = useState(false);

    const { data, setData, post, processing, errors } = useForm({
        exam_number: '',
        password: '',
    });

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        post('/exam/login');
    }

    return (
        <>
            <Head title={`Masuk Ruang Ujian — ${props.appName}`} />
            <AuthSplitLayout
                school={props.school}
                appName={props.appName}
                subtitle="Sistem Asesmen Berbasis Komputer"
                rules={EXAM_RULES}
                badgeLabel="Portal Peserta Terkoneksi • Siap Ujian"
            >
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-7 shadow-xs sm:p-8">
                    <div className="mb-6">
                        <h2 className="text-2xl font-bold tracking-tight text-[#182019]">Masuk Ruang Ujian</h2>
                        <p className="mt-1 text-sm text-[#526055]">
                            Masukkan nomor peserta dan kata sandi dari kartu ujian Anda.
                        </p>
                    </div>

                    <form onSubmit={handleSubmit} className="space-y-4">
                        <div>
                            <label
                                htmlFor="exam_number"
                                className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                            >
                                Nomor Ujian
                            </label>
                            <input
                                id="exam_number"
                                type="text"
                                autoComplete="username"
                                placeholder="Contoh: 2026-XII-001"
                                value={data.exam_number}
                                onChange={(event) => setData('exam_number', event.target.value)}
                                className={`h-11 w-full rounded-lg border px-3.5 font-mono text-sm text-[#182019] placeholder:font-sans placeholder:text-[#526055]/60 focus:border-[#54A042] focus:outline-none ${
                                    errors.exam_number
                                        ? 'border-[#C82828] bg-[#FDECEC]/30'
                                        : 'border-[#DCE2DA] bg-white'
                                }`}
                            />
                            {errors.exam_number && (
                                <p className="mt-1.5 text-xs font-medium text-[#C82828]">{errors.exam_number}</p>
                            )}
                        </div>

                        <div>
                            <label htmlFor="password" className="mb-1.5 block text-[13px] font-semibold text-[#182019]">
                                Kata Sandi
                            </label>
                            <div className="relative">
                                <input
                                    id="password"
                                    type={showPassword ? 'text' : 'password'}
                                    autoComplete="current-password"
                                    placeholder="Masukkan kata sandi"
                                    value={data.password}
                                    onChange={(event) => setData('password', event.target.value)}
                                    className={`h-11 w-full rounded-lg border pr-11 pl-3.5 text-sm text-[#182019] placeholder:text-[#526055]/60 focus:border-[#54A042] focus:outline-none ${
                                        errors.password
                                            ? 'border-[#C82828] bg-[#FDECEC]/30'
                                            : 'border-[#DCE2DA] bg-white'
                                    }`}
                                />
                                <button
                                    type="button"
                                    onClick={() => setShowPassword((prev) => !prev)}
                                    aria-label={showPassword ? 'Sembunyikan kata sandi' : 'Lihat kata sandi'}
                                    className="absolute inset-y-0 right-0 flex items-center px-3 text-[#526055] hover:text-[#182019]"
                                >
                                    {showPassword ? (
                                        <EyeOff className="h-4 w-4" strokeWidth={1.75} />
                                    ) : (
                                        <Eye className="h-4 w-4" strokeWidth={1.75} />
                                    )}
                                </button>
                            </div>
                            {errors.password && (
                                <p className="mt-1.5 text-xs font-medium text-[#C82828]">{errors.password}</p>
                            )}
                        </div>

                        <button
                            type="submit"
                            disabled={processing}
                            className="mt-2 flex min-h-[44px] w-full items-center justify-center gap-2 rounded-lg bg-[#54A042] px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-[#3F7F30] active:translate-y-px disabled:opacity-60"
                        >
                            <span>{processing ? 'Memverifikasi...' : 'Masuk ke Portal Ujian'}</span>
                            <ArrowRight className="h-4 w-4" strokeWidth={1.75} />
                        </button>
                    </form>

                    <div className="mt-5 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3.5 py-2.5 text-xs text-[#526055]">
                        Akun terkunci atau terblokir saat ujian? Hubungi proktor ruangan Anda untuk pembukaan blokir.
                    </div>
                </div>

                <div className="mt-5 text-center">
                    <Link
                        href="/login"
                        className="inline-flex items-center gap-1.5 text-xs font-semibold text-[#526055] transition hover:text-[#2E6B20]"
                    >
                        <KeyRound className="h-3.5 w-3.5" strokeWidth={1.75} />
                        <span>Masuk sebagai Admin / Proktor / Guru</span>
                    </Link>
                </div>
            </AuthSplitLayout>
        </>
    );
}
