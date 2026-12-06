import { Link } from '@inertiajs/react';
import { ChevronLeft, ChevronRight } from 'lucide-react';

import type { Paginator } from '@/types';

interface PaginationProps<T> {
    paginator: Paginator<T>;
}

export function Pagination<T>({ paginator }: PaginationProps<T>) {
    if (paginator.last_page <= 1) {
        return null;
    }

    return (
        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[#DCE2DA] px-5 py-3 text-xs text-[#526055]">
            <div className="tabular-nums">
                Menampilkan {paginator.from ?? 0}–{paginator.to ?? 0} dari {paginator.total} data
            </div>
            <nav aria-label="Navigasi halaman" className="flex flex-wrap items-center gap-1">
                {paginator.links.map((link, index) => {
                    const isPrev = link.label.toLowerCase().includes('previous');
                    const isNext = link.label.toLowerCase().includes('next');

                    const content = isPrev ? (
                        <ChevronLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                    ) : isNext ? (
                        <ChevronRight className="h-3.5 w-3.5" strokeWidth={1.75} />
                    ) : (
                        link.label
                    );

                    if (!link.url) {
                        return (
                            <span
                                key={`${link.label}-${index}`}
                                className="inline-flex h-8 min-w-[32px] items-center justify-center rounded-md px-2 text-[#526055]/50"
                            >
                                {content}
                            </span>
                        );
                    }

                    return (
                        <Link
                            key={`${link.label}-${index}`}
                            href={link.url}
                            preserveScroll
                            className={`inline-flex h-8 min-w-[32px] items-center justify-center rounded-md border px-2.5 font-semibold tabular-nums transition ${
                                link.active
                                    ? 'border-[#54A042] bg-[#54A042] text-white'
                                    : 'border-[#DCE2DA] bg-white text-[#182019] hover:bg-[#EEF2ED]'
                            }`}
                        >
                            {content}
                        </Link>
                    );
                })}
            </nav>
        </div>
    );
}
