import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { ArrowLeft, ArrowRight, Eye, EyeOff } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { AuthSplitLayout } from '@/components/AuthSplitLayout';
import type { SharedPageProps } from '@/types';

const STAFF_RULES = [
    'Gunakan akun staf sesuai peran: Administrator, Proktor Ruangan, atau Guru Mapel.',
    'Pastikan identitas sekolah dan logo pada menu Profil Sekolah telah sesuai jenjang unit.',
    'Seluruh perubahan token, reset ujian, dan profil tercatat dalam log audit sistem.',
];

export default function StaffLogin() {
    const { props } = usePage<SharedPageProps>();
    const [showPassword, setShowPassword] = useState(false);

    const { data, setData, post, processing, errors } = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        post('/login');
    }

    return (
        <>
            <Head title={`Masuk Portal Staf — ${props.appName}`} />
            <AuthSplitLayout
                school={props.school}
                appName={props.appName}
                subtitle="Konsol Operasional & Pengawasan Ujian"
                rules={STAFF_RULES}
                badgeLabel="Akses Staf Terproteksi • Admin / Proktor / Guru"
            >
                <div className="rounded-xl border border-[#DCE2DA] bg-white p-7 shadow-xs sm:p-8">
                    <div className="mb-6">
                        <h2 className="text-2xl font-bold tracking-tight text-[#182019]">Masuk Portal Staf</h2>
                        <p className="mt-1 text-sm text-[#526055]">
                            Masuk untuk mengelola bank soal, jadwal, pengawasan ruang, atau pengaturan sekolah.
                        </p>
                    </div>

                    <form onSubmit={handleSubmit} className="space-y-4">
                        <div>
                            <label htmlFor="email" className="mb-1.5 block text-[13px] font-semibold text-[#182019]">
                                Email Staf
                            </label>
                            <input
                                id="email"
                                type="email"
                                autoComplete="email"
                                placeholder="nama@sekolah.sch.id"
                                value={data.email}
                                onChange={(event) => setData('email', event.target.value)}
                                className={`h-11 w-full rounded-lg border px-3.5 text-sm text-[#182019] placeholder:text-[#526055]/60 focus:border-[#54A042] focus:outline-none ${
                                    errors.email ? 'border-[#C82828] bg-[#FDECEC]/30' : 'border-[#DCE2DA] bg-white'
                                }`}
                            />
                            {errors.email && (
                                <p className="mt-1.5 text-xs font-medium text-[#C82828]">{errors.email}</p>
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

                        <label className="flex cursor-pointer items-center gap-2 text-xs text-[#526055]">
                            <input
                                type="checkbox"
                                checked={data.remember}
                                onChange={(event) => setData('remember', event.target.checked)}
                                className="h-4 w-4 rounded border-[#DCE2DA] accent-[#54A042]"
                            />
                            <span>Pertahankan sesi masuk di perangkat ini</span>
                        </label>

                        <button
                            type="submit"
                            disabled={processing}
                            className="flex min-h-[44px] w-full items-center justify-center gap-2 rounded-lg bg-[#54A042] px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-[#3F7F30] active:translate-y-px disabled:opacity-60"
                        >
                            <span>{processing ? 'Memproses...' : 'Masuk ke Konsol'}</span>
                            <ArrowRight className="h-4 w-4" strokeWidth={1.75} />
                        </button>
                    </form>
                </div>

                <div className="mt-5 text-center">
                    <Link
                        href="/exam/login"
                        className="inline-flex items-center gap-1.5 text-xs font-semibold text-[#526055] transition hover:text-[#2E6B20]"
                    >
                        <ArrowLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                        <span>Kembali ke Portal Login Peserta</span>
                    </Link>
                </div>
            </AuthSplitLayout>
        </>
    );
}
