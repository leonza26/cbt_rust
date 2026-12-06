export type UserRole = 'admin' | 'proktor' | 'guru';

export interface AuthUser {
    id: string;
    name: string;
    email: string;
    role: UserRole;
}

export interface SchoolSummary {
    school_name: string;
    education_level: string;
    logo_path: string | null;
    active_academic_year: string;
    letterhead_line_1: string | null;
    letterhead_line_2: string | null;
}

export interface PaginatorLink {
    url: string | null;
    label: string;
    page: number | null;
    active: boolean;
}

export interface Paginator<T> {
    current_page: number;
    data: T[];
    from: number | null;
    last_page: number;
    links: PaginatorLink[];
    per_page: number;
    to: number | null;
    total: number;
}

export interface SharedPageProps {
    [key: string]: unknown;
    appName: string;
    authUser: AuthUser | null;
    school: SchoolSummary;
    status: string | null;
}
