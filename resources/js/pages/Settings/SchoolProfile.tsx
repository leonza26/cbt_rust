import { Head, useForm, usePage } from '@inertiajs/react';
import { Save, Trash2, Upload } from 'lucide-react';
import { useEffect, useState, type ChangeEvent, type FormEvent } from 'react';

import { SchoolLogo } from '@/components/SchoolLogo';
import { StaffLayout } from '@/layouts/StaffLayout';
import type { SharedPageProps } from '@/types';

interface SchoolProfileRecord {
    id: string;
    school_name: string;
    education_level: string;
    npsn_nsm: string | null;
    address: string | null;
    phone: string | null;
    email: string | null;
    headmaster_name: string | null;
    headmaster_nip: string | null;
    logo_path: string | null;
    letterhead_line_1: string | null;
    letterhead_line_2: string | null;
    active_academic_year: string;
}

interface ExamGlobalSettings {
    token_ttl_seconds: number;
    default_max_tab_leaves: number;
    welcome_message: string;
    finish_message: string;
}

interface SchoolProfilePageProps {
    profile: SchoolProfileRecord;
    examGlobal: ExamGlobalSettings;
}

const EDUCATION_LEVELS = ['MA', 'MTs', 'MI', 'SMA', 'SMK'];

export default function SchoolProfile({ profile, examGlobal }: SchoolProfilePageProps) {
    const { props } = usePage<SharedPageProps>();

    const profileForm = useForm<{
        school_name: string;
        education_level: string;
        npsn_nsm: string;
        address: string;
        phone: string;
        email: string;
        headmaster_name: string;
        headmaster_nip: string;
        letterhead_line_1: string;
        letterhead_line_2: string;
        active_academic_year: string;
        logo: File | null;
        remove_logo: boolean;
    }>({
        school_name: profile.school_name,
        education_level: profile.education_level,
        npsn_nsm: profile.npsn_nsm ?? '',
        address: profile.address ?? '',
        phone: profile.phone ?? '',
        email: profile.email ?? '',
        headmaster_name: profile.headmaster_name ?? '',
        headmaster_nip: profile.headmaster_nip ?? '',
        letterhead_line_1: profile.letterhead_line_1 ?? '',
        letterhead_line_2: profile.letterhead_line_2 ?? '',
        active_academic_year: profile.active_academic_year,
        logo: null,
        remove_logo: false,
    });

    const examForm = useForm({
        token_ttl_seconds: examGlobal.token_ttl_seconds,
        default_max_tab_leaves: examGlobal.default_max_tab_leaves,
        welcome_message: examGlobal.welcome_message,
        finish_message: examGlobal.finish_message,
    });

    const [objectLogoUrl, setObjectLogoUrl] = useState<string | null>(null);

    useEffect(() => {
        if (!profileForm.data.logo) {
            setObjectLogoUrl(null);
            return;
        }
        const url = URL.createObjectURL(profileForm.data.logo);
        setObjectLogoUrl(url);
        return () => URL.revokeObjectURL(url);
    }, [profileForm.data.logo]);

    const previewLogoUrl = profileForm.data.remove_logo ? null : (objectLogoUrl ?? profile.logo_path);

    function handleLogoSelect(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0] ?? null;
        profileForm.setData((prev) => ({
            ...prev,
            logo: file,
            remove_logo: false,
        }));
    }

    function submitProfile(event: FormEvent) {
        event.preventDefault();
        profileForm.post('/settings/school-profile', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => profileForm.setData('logo', null),
        });
    }

    function submitExamSettings(event: FormEvent) {
        event.preventDefault();
        examForm.post('/settings/exam', {
            preserveScroll: true,
        });
    }

    return (
        <StaffLayout title="Profil Sekolah & Pengaturan Ujian">
            <Head title={`Profil Sekolah — ${props.appName}`} />

            <div className="space-y-6">
                <form onSubmit={submitProfile} className="rounded-xl border border-[#DCE2DA] bg-white p-6">
                    <div className="border-b border-[#DCE2DA] pb-4">
                        <h2 className="text-lg font-semibold text-[#182019]">Identitas Lembaga & Logo Master</h2>
                        <p className="mt-1 text-sm text-[#526055]">
                            Logo dan identitas ini tampil dinamis pada halaman Login, Sidebar 3 Role, Kartu Peserta, dan
                            Kop Laporan PDF.
                        </p>
                    </div>

                    <div className="mt-6 grid grid-cols-1 gap-6 lg:grid-cols-12">
                        <div className="space-y-4 lg:col-span-4">
                            <div className="rounded-xl bg-[#54A042] p-4 text-white">
                                <div className="text-[11px] font-semibold uppercase tracking-wider text-white/80">
                                    Pratinjau di Sidebar & Login
                                </div>
                                <div className="mt-3 flex items-center gap-3">
                                    <SchoolLogo
                                        logoPath={previewLogoUrl}
                                        schoolName={profileForm.data.school_name}
                                        size="lg"
                                        variant="on-emerald"
                                    />
                                    <div className="min-w-0">
                                        <div className="truncate text-sm font-bold text-white">
                                            {profileForm.data.school_name || 'Nama Sekolah'}
                                        </div>
                                        <div className="text-xs text-white/85">
                                            {profileForm.data.education_level} • {props.appName}
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <div>
                                <label htmlFor="logo" className="mb-1.5 block text-[13px] font-semibold text-[#182019]">
                                    Upload Logo Lembaga (PNG/JPG/WebP, maks 2 MB)
                                </label>
                                <label
                                    htmlFor="logo"
                                    className="flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-dashed border-[#DCE2DA] bg-[#F7F8F6] px-4 py-3 text-xs font-semibold text-[#182019] transition hover:border-[#54A042] hover:bg-[#EAF4E7]"
                                >
                                    <Upload className="h-4 w-4 text-[#54A042]" strokeWidth={1.75} />
                                    <span>
                                        {profileForm.data.logo ? profileForm.data.logo.name : 'Pilih file logo resmi'}
                                    </span>
                                    <input
                                        id="logo"
                                        type="file"
                                        accept="image/png,image/jpeg,image/webp,image/gif"
                                        onChange={handleLogoSelect}
                                        className="sr-only"
                                    />
                                </label>
                                {profileForm.errors.logo && (
                                    <p className="mt-1.5 text-xs font-medium text-[#C82828]">
                                        {profileForm.errors.logo}
                                    </p>
                                )}

                                {(profile.logo_path || profileForm.data.logo) && !profileForm.data.remove_logo && (
                                    <button
                                        type="button"
                                        onClick={() =>
                                            profileForm.setData((prev) => ({
                                                ...prev,
                                                logo: null,
                                                remove_logo: true,
                                            }))
                                        }
                                        className="mt-2 inline-flex items-center gap-1.5 text-xs font-semibold text-[#C82828] hover:underline"
                                    >
                                        <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                        <span>Hapus logo terunggah</span>
                                    </button>
                                )}
                            </div>
                        </div>

                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:col-span-8">
                            <div className="sm:col-span-2">
                                <label
                                    htmlFor="school_name"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Nama Sekolah / Madrasah
                                </label>
                                <input
                                    id="school_name"
                                    type="text"
                                    value={profileForm.data.school_name}
                                    onChange={(e) => profileForm.setData('school_name', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                                {profileForm.errors.school_name && (
                                    <p className="mt-1 text-xs font-medium text-[#C82828]">
                                        {profileForm.errors.school_name}
                                    </p>
                                )}
                            </div>

                            <div>
                                <label
                                    htmlFor="education_level"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Jenjang Lembaga
                                </label>
                                <input
                                    id="education_level"
                                    type="text"
                                    value={profileForm.data.education_level}
                                    onChange={(e) => profileForm.setData('education_level', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                                <div className="mt-1.5 flex flex-wrap gap-1.5">
                                    {EDUCATION_LEVELS.map((level) => (
                                        <button
                                            key={level}
                                            type="button"
                                            onClick={() => profileForm.setData('education_level', level)}
                                            className={`rounded px-2 py-0.5 text-xs font-semibold transition ${
                                                profileForm.data.education_level === level
                                                    ? 'bg-[#54A042] text-white'
                                                    : 'bg-[#EEF2ED] text-[#526055] hover:bg-[#DCE2DA]'
                                            }`}
                                        >
                                            {level}
                                        </button>
                                    ))}
                                </div>
                                {profileForm.errors.education_level && (
                                    <p className="mt-1 text-xs font-medium text-[#C82828]">
                                        {profileForm.errors.education_level}
                                    </p>
                                )}
                            </div>

                            <div>
                                <label
                                    htmlFor="active_academic_year"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Tahun Ajaran Aktif
                                </label>
                                <input
                                    id="active_academic_year"
                                    type="text"
                                    value={profileForm.data.active_academic_year}
                                    onChange={(e) => profileForm.setData('active_academic_year', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                                />
                                {profileForm.errors.active_academic_year && (
                                    <p className="mt-1 text-xs font-medium text-[#C82828]">
                                        {profileForm.errors.active_academic_year}
                                    </p>
                                )}
                            </div>

                            <div>
                                <label
                                    htmlFor="npsn_nsm"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    NPSN / NSM
                                </label>
                                <input
                                    id="npsn_nsm"
                                    type="text"
                                    value={profileForm.data.npsn_nsm}
                                    onChange={(e) => profileForm.setData('npsn_nsm', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                                />
                            </div>

                            <div>
                                <label
                                    htmlFor="phone"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Telepon
                                </label>
                                <input
                                    id="phone"
                                    type="text"
                                    value={profileForm.data.phone}
                                    onChange={(e) => profileForm.setData('phone', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                            </div>

                            <div>
                                <label
                                    htmlFor="email"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Email Lembaga
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    value={profileForm.data.email}
                                    onChange={(e) => profileForm.setData('email', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                                {profileForm.errors.email && (
                                    <p className="mt-1 text-xs font-medium text-[#C82828]">
                                        {profileForm.errors.email}
                                    </p>
                                )}
                            </div>

                            <div>
                                <label
                                    htmlFor="headmaster_name"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Nama Kepala Sekolah / Madrasah
                                </label>
                                <input
                                    id="headmaster_name"
                                    type="text"
                                    value={profileForm.data.headmaster_name}
                                    onChange={(e) => profileForm.setData('headmaster_name', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                            </div>

                            <div>
                                <label
                                    htmlFor="headmaster_nip"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    NIP / NIY Kepala Sekolah
                                </label>
                                <input
                                    id="headmaster_nip"
                                    type="text"
                                    value={profileForm.data.headmaster_nip}
                                    onChange={(e) => profileForm.setData('headmaster_nip', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                                />
                            </div>

                            <div>
                                <label
                                    htmlFor="letterhead_line_1"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Kop Surat Baris 1 (Yayasan / Kementerian)
                                </label>
                                <input
                                    id="letterhead_line_1"
                                    type="text"
                                    value={profileForm.data.letterhead_line_1}
                                    onChange={(e) => profileForm.setData('letterhead_line_1', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                            </div>

                            <div>
                                <label
                                    htmlFor="letterhead_line_2"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Kop Surat Baris 2 (Nama Satuan Pendidikan)
                                </label>
                                <input
                                    id="letterhead_line_2"
                                    type="text"
                                    value={profileForm.data.letterhead_line_2}
                                    onChange={(e) => profileForm.setData('letterhead_line_2', e.target.value)}
                                    className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                            </div>

                            <div className="sm:col-span-2">
                                <label
                                    htmlFor="address"
                                    className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                                >
                                    Alamat Lengkap
                                </label>
                                <textarea
                                    id="address"
                                    rows={2}
                                    value={profileForm.data.address}
                                    onChange={(e) => profileForm.setData('address', e.target.value)}
                                    className="w-full rounded-lg border border-[#DCE2DA] px-3 py-2 text-sm focus:border-[#54A042] focus:outline-none"
                                />
                            </div>
                        </div>
                    </div>

                    <div className="mt-6 flex justify-end border-t border-[#DCE2DA] pt-4">
                        <button
                            type="submit"
                            disabled={profileForm.processing}
                            className="inline-flex min-h-[40px] items-center gap-2 rounded-lg bg-[#54A042] px-5 py-2 text-sm font-semibold text-white transition hover:bg-[#3F7F30] disabled:opacity-60"
                        >
                            <Save className="h-4 w-4" strokeWidth={1.75} />
                            <span>{profileForm.processing ? 'Menyimpan...' : 'Simpan Profil Sekolah'}</span>
                        </button>
                    </div>
                </form>

                <form onSubmit={submitExamSettings} className="rounded-xl border border-[#DCE2DA] bg-white p-6">
                    <div className="border-b border-[#DCE2DA] pb-4">
                        <h2 className="text-lg font-semibold text-[#182019]">Pengaturan Ujian Global</h2>
                        <p className="mt-1 text-sm text-[#526055]">
                            Konfigurasi baku masa berlaku token, batas perpindahan tab, serta pesan siswa saat memulai
                            dan menyelesaikan ujian.
                        </p>
                    </div>

                    <div className="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2">
                        <div>
                            <label
                                htmlFor="token_ttl_seconds"
                                className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                            >
                                Masa Berlaku Token (Detik)
                            </label>
                            <input
                                id="token_ttl_seconds"
                                type="number"
                                min={60}
                                max={86400}
                                value={examForm.data.token_ttl_seconds}
                                onChange={(e) => examForm.setData('token_ttl_seconds', Number(e.target.value))}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                            />
                            {examForm.errors.token_ttl_seconds && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">
                                    {examForm.errors.token_ttl_seconds}
                                </p>
                            )}
                        </div>

                        <div>
                            <label
                                htmlFor="default_max_tab_leaves"
                                className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                            >
                                Batas Baku Pindah Tab (Kali)
                            </label>
                            <input
                                id="default_max_tab_leaves"
                                type="number"
                                min={1}
                                max={20}
                                value={examForm.data.default_max_tab_leaves}
                                onChange={(e) => examForm.setData('default_max_tab_leaves', Number(e.target.value))}
                                className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 font-mono text-sm focus:border-[#54A042] focus:outline-none"
                            />
                            {examForm.errors.default_max_tab_leaves && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">
                                    {examForm.errors.default_max_tab_leaves}
                                </p>
                            )}
                        </div>

                        <div>
                            <label
                                htmlFor="welcome_message"
                                className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                            >
                                Pesan Sambutan Portal Peserta
                            </label>
                            <textarea
                                id="welcome_message"
                                rows={3}
                                value={examForm.data.welcome_message}
                                onChange={(e) => examForm.setData('welcome_message', e.target.value)}
                                className="w-full rounded-lg border border-[#DCE2DA] px-3 py-2 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                            {examForm.errors.welcome_message && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">
                                    {examForm.errors.welcome_message}
                                </p>
                            )}
                        </div>

                        <div>
                            <label
                                htmlFor="finish_message"
                                className="mb-1.5 block text-[13px] font-semibold text-[#182019]"
                            >
                                Pesan Selesai Ujian
                            </label>
                            <textarea
                                id="finish_message"
                                rows={3}
                                value={examForm.data.finish_message}
                                onChange={(e) => examForm.setData('finish_message', e.target.value)}
                                className="w-full rounded-lg border border-[#DCE2DA] px-3 py-2 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                            {examForm.errors.finish_message && (
                                <p className="mt-1 text-xs font-medium text-[#C82828]">
                                    {examForm.errors.finish_message}
                                </p>
                            )}
                        </div>
                    </div>

                    <div className="mt-6 flex justify-end border-t border-[#DCE2DA] pt-4">
                        <button
                            type="submit"
                            disabled={examForm.processing}
                            className="inline-flex min-h-[40px] items-center gap-2 rounded-lg border border-[#DCE2DA] bg-white px-5 py-2 text-sm font-semibold text-[#182019] transition hover:bg-[#EEF2ED] disabled:opacity-60"
                        >
                            <Save className="h-4 w-4 text-[#54A042]" strokeWidth={1.75} />
                            <span>{examForm.processing ? 'Menyimpan...' : 'Simpan Pengaturan Ujian'}</span>
                        </button>
                    </div>
                </form>
            </div>
        </StaffLayout>
    );
}
