import { Link, router, usePage } from '@inertiajs/react';
import {
    Activity,
    Archive,
    BarChart3,
    BookOpen,
    Building2,
    CalendarClock,
    CalendarRange,
    ClipboardCheck,
    FileCheck2,
    FolderOpen,
    KeyRound,
    Layers,
    LayoutDashboard,
    LogOut,
    Menu,
    ScrollText,
    ShieldCheck,
    Sparkles,
    Users,
    UserCheck,
    X,
} from 'lucide-react';
import { useState, type ComponentType, type ReactNode } from 'react';

import { FlashToast } from '@/components/FlashToast';
import { SchoolLogo } from '@/components/SchoolLogo';
import type { SharedPageProps, UserRole } from '@/types';

interface NavItem {
    label: string;
    href?: string;
    icon: ComponentType<{ className?: string; strokeWidth?: number }>;
    roles: UserRole[];
    upcoming?: boolean;
}

interface NavGroup {
    heading: string;
    items: NavItem[];
}

const NAV_GROUPS: NavGroup[] = [
    {
        heading: 'UTAMA',
        items: [
            { label: 'Dashboard', href: '/dashboard', icon: LayoutDashboard, roles: ['admin', 'proktor', 'guru'] },
            { label: 'Live Proktor', href: '/proktor/monitor', icon: Activity, roles: ['admin', 'proktor'] },
        ],
    },
    {
        heading: 'MASTER DATA',
        items: [
            { label: 'Agama & Jurusan', href: '/master/references', icon: BookOpen, roles: ['admin'] },
            { label: 'Mata Pelajaran', href: '/subjects', icon: ClipboardCheck, roles: ['admin'] },
            { label: 'Kelas & Grup', href: '/groups', icon: Layers, roles: ['admin', 'proktor'] },
            { label: 'Peserta & Kartu', href: '/students', icon: UserCheck, roles: ['admin', 'proktor'] },
            { label: 'Akun Staf', href: '/users', icon: Users, roles: ['admin'] },
        ],
    },
    {
        heading: 'BANK SOAL',
        items: [
            { label: 'Bank Soal', href: '/question-banks', icon: FileCheck2, roles: ['admin', 'guru'] },
            { label: 'Bank Soal Adaptif', href: '/adaptive-banks', icon: Sparkles, roles: ['admin', 'guru'] },
            { label: 'Media Manager', href: '/media', icon: FolderOpen, roles: ['admin', 'guru'] },
        ],
    },
    {
        heading: 'UJIAN & PENILAIAN',
        items: [
            { label: 'Event Ujian', href: '/events', icon: CalendarRange, roles: ['admin'] },
            { label: 'Jadwal & Sesi', href: '/schedules', icon: CalendarClock, roles: ['admin', 'proktor'] },
            { label: 'Koreksi Esai & Argumen', href: '/grading', icon: ClipboardCheck, roles: ['admin', 'guru'] },
            { label: 'Analisis & Laporan', href: '/reports', icon: BarChart3, roles: ['admin', 'proktor', 'guru'] },
        ],
    },
    {
        heading: 'SISTEM',
        items: [
            {
                label: 'Profil Sekolah & Ujian',
                href: '/settings/school-profile',
                icon: Building2,
                roles: ['admin'],
            },
            { label: 'Backup & Restore', href: '/system/backups', icon: Archive, roles: ['admin'] },
            { label: 'Audit Log', href: '/system/audit-logs', icon: ScrollText, roles: ['admin'] },
        ],
    },
];

const ROLE_LABELS: Record<UserRole, string> = {
    admin: 'Administrator',
    proktor: 'Proktor Ruangan',
    guru: 'Guru Mapel',
};

interface StaffLayoutProps {
    title: string;
    actions?: ReactNode;
    children: ReactNode;
}

export function StaffLayout({ title, actions, children }: StaffLayoutProps) {
    const { props, url } = usePage<SharedPageProps>();
    const [mobileOpen, setMobileOpen] = useState(false);

    const user = props.authUser;
    const school = props.school;
    const role: UserRole = user?.role ?? 'guru';

    const visibleGroups = NAV_GROUPS.map((group) => ({
        ...group,
        items: group.items.filter((item) => item.roles.includes(role)),
    })).filter((group) => group.items.length > 0);

    function handleLogout() {
        router.post('/logout');
    }

    const sidebarContent = (
        <div className="flex h-full flex-col bg-[#54A042] text-white">
            <div className="flex items-center gap-3 border-b border-white/20 px-4 py-4">
                <SchoolLogo
                    logoPath={school.logo_path}
                    schoolName={school.school_name}
                    size="md"
                    variant="on-emerald"
                />
                <div className="min-w-0 flex-1">
                    <div className="truncate text-sm font-bold leading-tight text-white">{school.school_name}</div>
                    <div className="mt-0.5 truncate text-xs text-white/80">
                        {school.education_level} • {props.appName}
                    </div>
                </div>
                <button
                    type="button"
                    onClick={() => setMobileOpen(false)}
                    aria-label="Tutup menu navigasi"
                    className="rounded-md p-1 text-white/90 hover:bg-white/15 md:hidden"
                >
                    <X className="h-5 w-5" strokeWidth={1.75} />
                </button>
            </div>

            <nav className="flex-1 space-y-5 overflow-y-auto px-3 py-4">
                {visibleGroups.map((group) => (
                    <div key={group.heading}>
                        <div className="px-2.5 pb-1.5 text-[11px] font-semibold tracking-wider text-white/75">
                            {group.heading}
                        </div>
                        <ul className="space-y-1">
                            {group.items.map((item) => {
                                const Icon = item.icon;
                                const isActive = Boolean(item.href && url.startsWith(item.href));

                                if (item.href) {
                                    return (
                                        <li key={item.label}>
                                            <Link
                                                href={item.href}
                                                onClick={() => setMobileOpen(false)}
                                                className={`flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm transition duration-150 ${
                                                    isActive
                                                        ? 'bg-white font-semibold text-[#2E6B20] shadow-xs'
                                                        : 'text-white/92 hover:bg-white/15 hover:text-white'
                                                }`}
                                            >
                                                <Icon className="h-4 w-4 shrink-0" strokeWidth={1.75} />
                                                <span className="truncate">{item.label}</span>
                                            </Link>
                                        </li>
                                    );
                                }

                                return (
                                    <li key={item.label}>
                                        <div
                                            title="Tersedia pada Milestone 3 & 4"
                                            className="flex cursor-not-allowed items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-sm text-white/65"
                                        >
                                            <div className="flex min-w-0 items-center gap-2.5">
                                                <Icon className="h-4 w-4 shrink-0" strokeWidth={1.75} />
                                                <span className="truncate">{item.label}</span>
                                            </div>
                                            {item.upcoming && (
                                                <span className="shrink-0 rounded bg-white/15 px-1.5 py-0.5 text-[10px] font-medium text-white/85">
                                                    Segera
                                                </span>
                                            )}
                                        </div>
                                    </li>
                                );
                            })}
                        </ul>
                    </div>
                ))}
            </nav>

            <div className="border-t border-white/20 p-3">
                <div className="rounded-lg border border-white/25 bg-white/15 p-3">
                    <div className="flex items-center gap-2">
                        <ShieldCheck className="h-4 w-4 shrink-0 text-white" strokeWidth={1.75} />
                        <span className="text-[11px] font-semibold uppercase tracking-wide text-white/85">
                            {ROLE_LABELS[role]}
                        </span>
                    </div>
                    <div className="mt-1 truncate text-sm font-semibold text-white">
                        {user?.name ?? 'Pengguna Staf'}
                    </div>
                    <div className="truncate text-xs text-white/80">{user?.email ?? ''}</div>
                    <div className="mt-3 flex gap-2">
                        <Link
                            href="/account/password"
                            title="Ubah kata sandi"
                            className="flex items-center justify-center rounded-lg border border-white/30 bg-white/10 px-2.5 py-1.5 text-xs font-semibold text-white transition hover:bg-white/20"
                        >
                            <KeyRound className="h-3.5 w-3.5" strokeWidth={1.75} />
                        </Link>
                        <button
                            type="button"
                            onClick={handleLogout}
                            className="flex flex-1 items-center justify-center gap-1.5 rounded-lg border border-white/30 bg-white/10 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-white/20"
                        >
                            <LogOut className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Keluar
                        </button>
                    </div>
                </div>
            </div>
        </div>
    );

    return (
        <div className="flex min-h-[100dvh] bg-[#F7F8F6] text-[#182019]">
            <aside className="hidden w-[248px] shrink-0 md:block md:sticky md:top-0 md:h-[100dvh]">
                {sidebarContent}
            </aside>

            {mobileOpen && (
                <div className="fixed inset-0 z-50 flex md:hidden">
                    <div className="fixed inset-0 bg-[#182019]/40" onClick={() => setMobileOpen(false)} />
                    <aside className="relative z-10 w-[264px] max-w-[85vw] shrink-0">{sidebarContent}</aside>
                </div>
            )}

            <div className="flex min-w-0 flex-1 flex-col">
                <header className="sticky top-0 z-30 flex h-[60px] items-center justify-between gap-4 border-b border-[#DCE2DA] bg-white px-4 print:hidden sm:px-6">
                    <div className="flex min-w-0 items-center gap-3">
                        <button
                            type="button"
                            onClick={() => setMobileOpen(true)}
                            aria-label="Buka menu navigasi"
                            className="rounded-lg border border-[#DCE2DA] p-2 text-[#182019] hover:bg-[#EEF2ED] md:hidden"
                        >
                            <Menu className="h-4 w-4" strokeWidth={1.75} />
                        </button>
                        <h1 className="truncate text-base font-semibold tracking-tight text-[#182019] sm:text-lg">
                            {title}
                        </h1>
                    </div>

                    <div className="flex shrink-0 items-center gap-3">
                        <span className="hidden rounded-md border border-[#CFE3C9] bg-[#EAF4E7] px-2.5 py-1 text-xs font-semibold text-[#2E6B20] sm:inline-flex">
                            Tahun Ajaran {school.active_academic_year}
                        </span>
                        {actions}
                    </div>
                </header>

                <main className="mx-auto w-full max-w-[1400px] flex-1 p-4 sm:p-6">
                    <FlashToast message={props.status} />
                    {children}
                </main>
            </div>
        </div>
    );
}
