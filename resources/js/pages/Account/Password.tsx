import { Head, useForm } from '@inertiajs/react';
import { Save } from 'lucide-react';
import type { FormEvent } from 'react';

import { StaffLayout } from '@/layouts/StaffLayout';

export default function Password() {
    const { data, setData, post, processing, errors, reset } = useForm({
        current_password: '',
        password: '',
        password_confirmation: '',
    });

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        post('/account/password', {
            preserveScroll: true,
            onSuccess: () => reset(),
        });
    }

    return (
        <StaffLayout title="Ubah Kata Sandi Akun">
            <Head title="Ubah Kata Sandi — DiniyahCBT" />

            <form onSubmit={handleSubmit} className="max-w-lg rounded-xl border border-[#DCE2DA] bg-white p-6">
                <h2 className="text-base font-semibold text-[#182019]">Keamanan Akun Staf</h2>
                <p className="mt-1 text-xs text-[#526055]">
                    Mengubah kata sandi akan memperbarui keamanan sesi perangkat Anda.
                </p>

                <div className="mt-5 space-y-4">
                    <div>
                        <label htmlFor="cur_pw" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Kata Sandi Saat Ini
                        </label>
                        <input
                            id="cur_pw"
                            type="password"
                            value={data.current_password}
                            onChange={(e) => setData('current_password', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {errors.current_password && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{errors.current_password}</p>
                        )}
                    </div>

                    <div>
                        <label htmlFor="new_pw" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Kata Sandi Baru (min. 6 karakter)
                        </label>
                        <input
                            id="new_pw"
                            type="password"
                            value={data.password}
                            onChange={(e) => setData('password', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                        {errors.password && (
                            <p className="mt-1 text-xs font-medium text-[#C82828]">{errors.password}</p>
                        )}
                    </div>

                    <div>
                        <label htmlFor="conf_pw" className="mb-1.5 block text-xs font-semibold text-[#182019]">
                            Konfirmasi Kata Sandi Baru
                        </label>
                        <input
                            id="conf_pw"
                            type="password"
                            value={data.password_confirmation}
                            onChange={(e) => setData('password_confirmation', e.target.value)}
                            className="h-10 w-full rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                        />
                    </div>
                </div>

                <div className="mt-6 flex justify-end border-t border-[#DCE2DA] pt-4">
                    <button
                        type="submit"
                        disabled={processing}
                        className="inline-flex min-h-[38px] items-center gap-2 rounded-lg bg-[#54A042] px-4 py-2 text-xs font-semibold text-white hover:bg-[#3F7F30] disabled:opacity-60"
                    >
                        <Save className="h-3.5 w-3.5" strokeWidth={1.75} />
                        <span>{processing ? 'Menyimpan...' : 'Perbarui Kata Sandi'}</span>
                    </button>
                </div>
            </form>
        </StaffLayout>
    );
}
