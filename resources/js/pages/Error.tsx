import { Head, Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={`Kesalahan ${error.status} — DiniyahCBT`} />
            <div className="flex min-h-[100dvh] flex-col items-center justify-center bg-[#F7F8F6] px-6 text-[#182019]">
                <main className="w-full max-w-md rounded-xl border border-[#DCE2DA] bg-white p-8 text-center">
                    <div className="font-mono text-3xl font-bold text-[#54A042]">{error.status}</div>
                    <p className="mt-3 text-sm leading-relaxed text-[#526055]">{error.message}</p>
                    <Link
                        href="/exam/login"
                        className="mt-6 inline-flex min-h-[40px] items-center justify-center rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white transition hover:bg-[#3F7F30]"
                    >
                        Kembali ke Beranda
                    </Link>
                </main>
            </div>
        </>
    );
}
