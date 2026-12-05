import { CheckCircle2 } from 'lucide-react';
import type { ReactNode } from 'react';

import { SchoolLogo } from '@/components/SchoolLogo';
import type { SchoolSummary } from '@/types';

interface AuthSplitLayoutProps {
    school: SchoolSummary;
    appName: string;
    subtitle: string;
    rules: string[];
    badgeLabel: string;
    children: ReactNode;
}

export function AuthSplitLayout({ school, appName, subtitle, rules, badgeLabel, children }: AuthSplitLayoutProps) {
    return (
        <div className="flex min-h-[100dvh] flex-col bg-[#F7F8F6] text-[#182019] lg:flex-row">
            <section className="flex flex-col justify-between bg-[#54A042] px-6 py-8 text-white sm:px-10 sm:py-10 lg:w-[42%] lg:px-12 lg:py-12">
                <div>
                    <div className="flex items-center gap-3.5">
                        <SchoolLogo
                            logoPath={school.logo_path}
                            schoolName={school.school_name}
                            size="lg"
                            variant="on-emerald"
                        />
                        <div className="min-w-0">
                            <h1 className="text-lg font-bold leading-snug tracking-tight text-white sm:text-xl">
                                {school.school_name}
                            </h1>
                            <p className="mt-0.5 text-sm text-white/90">
                                {appName} — {subtitle}
                            </p>
                        </div>
                    </div>

                    <div className="mt-6 inline-flex items-center gap-2 rounded-lg border border-white/30 bg-white/15 px-3 py-1.5 text-xs font-semibold text-white">
                        <span className="h-2 w-2 rounded-full bg-white" />
                        <span>
                            {school.education_level} • Tahun Ajaran {school.active_academic_year}
                        </span>
                    </div>

                    <div className="mt-10 border-t border-white/20 pt-7">
                        <h2 className="text-xs font-semibold uppercase tracking-wider text-white/80">
                            KETENTUAN PELAKSANAAN
                        </h2>
                        <ul className="mt-4 space-y-3.5">
                            {rules.map((rule) => (
                                <li key={rule} className="flex items-start gap-3 text-sm leading-relaxed text-white/95">
                                    <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-white" strokeWidth={1.75} />
                                    <span>{rule}</span>
                                </li>
                            ))}
                        </ul>
                    </div>
                </div>

                <div className="mt-8 border-t border-white/20 pt-5">
                    <div className="inline-flex items-center gap-2 rounded-lg border border-white/30 bg-white/15 px-3 py-2 text-xs font-medium text-white">
                        <span className="h-2 w-2 rounded-full bg-white" />
                        <span>{badgeLabel}</span>
                    </div>
                </div>
            </section>

            <section className="flex flex-1 flex-col items-center justify-center px-5 py-10 sm:px-10 lg:w-[58%]">
                <div className="w-full max-w-[440px]">{children}</div>
            </section>
        </div>
    );
}
