import { GraduationCap } from 'lucide-react';

interface SchoolLogoProps {
    logoPath: string | null;
    schoolName: string;
    size?: 'sm' | 'md' | 'lg';
    variant?: 'on-emerald' | 'on-light';
}

const SIZE_CLASSES: Record<NonNullable<SchoolLogoProps['size']>, string> = {
    sm: 'h-9 w-9 p-1.5',
    md: 'h-11 w-11 p-1.5',
    lg: 'h-14 w-14 p-2',
};

export function SchoolLogo({ logoPath, schoolName, size = 'md', variant = 'on-emerald' }: SchoolLogoProps) {
    const surface = variant === 'on-emerald' ? 'bg-white shadow-xs' : 'bg-white border border-[#DCE2DA]';

    return (
        <div
            className={`flex shrink-0 items-center justify-center rounded-lg overflow-hidden ${surface} ${SIZE_CLASSES[size]}`}
        >
            {logoPath ? (
                <img src={logoPath} alt={`Logo ${schoolName}`} className="h-full w-full object-contain" />
            ) : (
                <GraduationCap className="h-full w-full text-[#54A042]" strokeWidth={1.75} />
            )}
        </div>
    );
}
