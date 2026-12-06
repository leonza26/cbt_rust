import { Head, router, usePage } from '@inertiajs/react';
import {
    AlertTriangle,
    ArrowDown,
    ArrowUp,
    Check,
    CheckCircle2,
    ChevronLeft,
    ChevronRight,
    Clock,
    CloudOff,
    Flag,
    Headphones,
    Maximize2,
    Send,
    Volume2,
    Wifi,
} from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { RichQuestionRenderer } from '@/components/RichQuestionRenderer';
import { SchoolLogo } from '@/components/SchoolLogo';
import { StatusBadge } from '@/components/StatusBadge';
import type { SharedPageProps } from '@/types';

interface SafeOption {
    id: string;
    option_html: string;
    require_argument: boolean;
}

interface QuestionItem {
    student_answer_id: string;
    display_order: number;
    question_id: string;
    question_type: number;
    layout: number;
    is_rtl: boolean;
    prompt_html: string;
    reference_html: string | null;
    audio_path: string | null;
    max_audio_plays: number;
    audio_play_count: number;
    direction: string;
    options: SafeOption[];
    pair_choices: string[];
    answer_payload: string | null;
    is_doubtful: boolean;
}

interface ExamMeta {
    schedule_id: string;
    schedule_alias: string;
    student_exam_id: string;
    duration_seconds: number;
    extra_minutes: number;
    remaining_seconds: number;
    min_test_minutes: number;
    elapsed_minutes: number;
    max_tab_leaves: number;
    tab_leave_count: number;
}

interface StudentInfo {
    id: string;
    exam_number: string;
    name: string;
    session_number: number;
    antiblock: boolean;
}

interface TakeProps {
    student: StudentInfo;
    examMeta: ExamMeta;
    questions: QuestionItem[];
}

interface DraftEntry {
    student_answer_id: string;
    answer_payload: string | null;
    is_doubtful: boolean;
}

interface ParsedPayload {
    option_id?: string;
    option_ids?: string[];
    pairs?: Record<string, string>;
    text?: string;
    order?: string[];
    argument?: string;
}

function readXsrfToken(): string {
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    if (match?.[1]) {
        return decodeURIComponent(match[1]);
    }
    return '';
}

function parsePayload(raw: string | null): ParsedPayload {
    if (!raw) return {};
    try {
        return JSON.parse(raw) as ParsedPayload;
    } catch {
        return {};
    }
}

function hasAnswerContent(type: number, raw: string | null): boolean {
    if (!raw) return false;
    const p = parsePayload(raw);
    if (type === 1 || type === 3 || type === 8) return Boolean(p.option_id);
    if (type === 4) return Boolean(p.option_ids && p.option_ids.length > 0);
    if (type === 5) return Boolean(p.pairs && Object.values(p.pairs).some((v) => v.trim().length > 0));
    if (type === 6 || type === 2) return Boolean(p.text && p.text.trim().length > 0);
    if (type === 7) return Boolean(p.order && p.order.length > 0);
    if (type === 9) return Boolean(p.option_id && p.argument && p.argument.trim().length > 0);
    return false;
}

function formatCountdown(seconds: number): string {
    const clamped = Math.max(0, seconds);
    const h = Math.floor(clamped / 3600);
    const m = Math.floor((clamped % 3600) / 60);
    const s = clamped % 60;
    return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export default function ExamTake({ student, examMeta, questions }: TakeProps) {
    const { props } = usePage<SharedPageProps>();
    const storageKey = `diniyahcbt_draft_${examMeta.student_exam_id}`;

    const [currentIndex, setCurrentIndex] = useState(0);
    const [remainingSeconds, setRemainingSeconds] = useState(examMeta.remaining_seconds);
    const [elapsedMinutes, setElapsedMinutes] = useState(examMeta.elapsed_minutes);
    const [tabLeaves, setTabLeaves] = useState(examMeta.tab_leave_count);
    const [cheatWarning, setCheatWarning] = useState<string | null>(null);
    const [syncState, setSyncState] = useState<'synced' | 'saving' | 'offline'>('synced');
    const [finishOpen, setFinishOpen] = useState(false);
    const [finishing, setFinishing] = useState(false);
    const [finishError, setFinishError] = useState<string | null>(null);

    const [audioCounts, setAudioCounts] = useState<Record<string, number>>(() =>
        Object.fromEntries(questions.map((q) => [q.student_answer_id, q.audio_play_count])),
    );
    const [audioError, setAudioError] = useState<string | null>(null);
    const audioRef = useRef<HTMLAudioElement | null>(null);

    // Local answers map hydrated with any unsent offline localStorage queue
    const [drafts, setDrafts] = useState<Record<string, DraftEntry>>(() => {
        const base: Record<string, DraftEntry> = {};
        for (const q of questions) {
            base[q.student_answer_id] = {
                student_answer_id: q.student_answer_id,
                answer_payload: q.answer_payload,
                is_doubtful: q.is_doubtful,
            };
        }
        try {
            const rawSaved = localStorage.getItem(storageKey);
            if (rawSaved) {
                const queued = JSON.parse(rawSaved) as Record<string, DraftEntry>;
                for (const [id, entry] of Object.entries(queued)) {
                    if (base[id]) {
                        base[id] = entry;
                    }
                }
            }
        } catch {
            // Ignore corrupted localStorage draft
        }
        return base;
    });

    const pendingQueueRef = useRef<Record<string, DraftEntry>>({});
    const flushTimerRef = useRef<number | null>(null);
    const retryDelayRef = useRef<number>(2000);
    const lastLeaveSentRef = useRef<number>(0);

    const persistQueue = useCallback(
        (queue: Record<string, DraftEntry>) => {
            try {
                if (Object.keys(queue).length === 0) {
                    localStorage.removeItem(storageKey);
                } else {
                    localStorage.setItem(storageKey, JSON.stringify(queue));
                }
            } catch {
                // Storage quota ignored gracefully
            }
        },
        [storageKey],
    );

    const flushPendingQueue = useCallback(async () => {
        const entries = Object.values(pendingQueueRef.current);
        if (entries.length === 0) {
            setSyncState('synced');
            return true;
        }

        setSyncState('saving');
        try {
            const response = await fetch('/api/exam/answers', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': readXsrfToken(),
                },
                body: JSON.stringify({ items: entries }),
            });

            if (!response.ok) {
                throw new Error(`HTTP ${response.status}`);
            }

            // Clear only flushed keys (keep any newer mutations made mid-flight)
            for (const flushed of entries) {
                const current = pendingQueueRef.current[flushed.student_answer_id];
                if (
                    current &&
                    current.answer_payload === flushed.answer_payload &&
                    current.is_doubtful === flushed.is_doubtful
                ) {
                    delete pendingQueueRef.current[flushed.student_answer_id];
                }
            }
            persistQueue(pendingQueueRef.current);
            retryDelayRef.current = 2000;
            setSyncState(Object.keys(pendingQueueRef.current).length === 0 ? 'synced' : 'saving');
            return true;
        } catch {
            setSyncState('offline');
            const delay = retryDelayRef.current;
            retryDelayRef.current = Math.min(15000, retryDelayRef.current * 2);
            if (flushTimerRef.current) window.clearTimeout(flushTimerRef.current);
            flushTimerRef.current = window.setTimeout(() => {
                void flushPendingQueue();
            }, delay);
            return false;
        }
    }, [persistQueue]);

    // Seed pending queue on mount if offline drafts existed in localStorage
    useEffect(() => {
        try {
            const rawSaved = localStorage.getItem(storageKey);
            if (rawSaved) {
                const queued = JSON.parse(rawSaved) as Record<string, DraftEntry>;
                if (Object.keys(queued).length > 0) {
                    pendingQueueRef.current = queued;
                    void flushPendingQueue();
                }
            }
        } catch {
            // Ignore
        }

        const handleOnline = () => {
            retryDelayRef.current = 2000;
            void flushPendingQueue();
        };
        window.addEventListener('online', handleOnline);
        return () => {
            window.removeEventListener('online', handleOnline);
            if (flushTimerRef.current) window.clearTimeout(flushTimerRef.current);
        };
    }, [storageKey, flushPendingQueue]);

    function updateDraft(studentAnswerId: string, answerPayload: string | null, isDoubtful: boolean) {
        const entry: DraftEntry = {
            student_answer_id: studentAnswerId,
            answer_payload: answerPayload,
            is_doubtful: isDoubtful,
        };
        setDrafts((prev) => ({ ...prev, [studentAnswerId]: entry }));
        pendingQueueRef.current[studentAnswerId] = entry;
        persistQueue(pendingQueueRef.current);
        setSyncState('saving');

        if (flushTimerRef.current) window.clearTimeout(flushTimerRef.current);
        flushTimerRef.current = window.setTimeout(() => {
            void flushPendingQueue();
        }, 350);
    }

    // Countdown tick + periodic server heartbeat
    useEffect(() => {
        const tick = window.setInterval(() => {
            setRemainingSeconds((prev) => {
                if (prev <= 1) {
                    window.clearInterval(tick);
                    router.visit(`/exam/schedules/${examMeta.schedule_id}/result`);
                    return 0;
                }
                return prev - 1;
            });
        }, 1000);

        const hb = window.setInterval(() => {
            void (async () => {
                try {
                    const resp = await fetch('/api/exam/heartbeat', {
                        method: 'POST',
                        headers: {
                            'Content-Type': 'application/json',
                            Accept: 'application/json',
                            'X-XSRF-TOKEN': readXsrfToken(),
                        },
                        body: JSON.stringify({ schedule_id: examMeta.schedule_id }),
                    });
                    if (!resp.ok) return;
                    const data = (await resp.json()) as {
                        status: string;
                        remaining_seconds: number;
                        elapsed_minutes?: number;
                    };
                    if (data.status === 'finished' || data.remaining_seconds <= 0) {
                        router.visit(`/exam/schedules/${examMeta.schedule_id}/result`);
                        return;
                    }
                    setRemainingSeconds(data.remaining_seconds);
                    if (typeof data.elapsed_minutes === 'number') {
                        setElapsedMinutes(data.elapsed_minutes);
                    }
                } catch {
                    // Heartbeat silently retries next interval
                }
            })();
        }, 20000);

        return () => {
            window.clearInterval(tick);
            window.clearInterval(hb);
        };
    }, [examMeta.schedule_id]);

    // Anti-cheat tab visibility monitoring
    useEffect(() => {
        function handleVisibility() {
            if (!document.hidden) return;
            const nowMs = Date.now();
            if (nowMs - lastLeaveSentRef.current < 2000) return;
            lastLeaveSentRef.current = nowMs;

            void (async () => {
                try {
                    const resp = await fetch('/api/exam/leave-counter', {
                        method: 'POST',
                        headers: {
                            'Content-Type': 'application/json',
                            Accept: 'application/json',
                            'X-XSRF-TOKEN': readXsrfToken(),
                        },
                        body: JSON.stringify({ schedule_id: examMeta.schedule_id, reason: 'visibility_hidden' }),
                    });
                    if (!resp.ok) return;
                    const data = (await resp.json()) as {
                        tab_leave_count: number;
                        max_tab_leaves: number;
                        blocked: boolean;
                        reason?: string;
                    };
                    setTabLeaves(data.tab_leave_count);
                    if (data.blocked) {
                        router.visit('/exam/login');
                    } else {
                        setCheatWarning(
                            `Peringatan keluar layar ujian (${data.tab_leave_count}/${data.max_tab_leaves}). Tetap di halaman ujian!`,
                        );
                    }
                } catch {
                    // Ignore network error during tab switch
                }
            })();
        }

        document.addEventListener('visibilitychange', handleVisibility);
        return () => document.removeEventListener('visibilitychange', handleVisibility);
    }, [examMeta.schedule_id]);

    const currentQuestion = questions[currentIndex] ?? null;
    const currentDraft = currentQuestion ? drafts[currentQuestion.student_answer_id] : undefined;
    const currentPayload = parsePayload(currentDraft?.answer_payload ?? null);

    const answeredCount = useMemo(
        () =>
            questions.filter((q) => {
                const d = drafts[q.student_answer_id];
                return hasAnswerContent(q.question_type, d?.answer_payload ?? null);
            }).length,
        [questions, drafts],
    );

    async function handleAudioPlayClick(q: QuestionItem) {
        setAudioError(null);
        const currentCount = audioCounts[q.student_answer_id] ?? 0;
        if (q.max_audio_plays > 0 && currentCount >= q.max_audio_plays) {
            setAudioError('Batas pemutaran audio untuk soal ini sudah habis.');
            return;
        }

        try {
            const resp = await fetch('/api/exam/audio-play', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': readXsrfToken(),
                },
                body: JSON.stringify({ student_answer_id: q.student_answer_id }),
            });
            const body = (await resp.json().catch(() => null)) as {
                audio_play_count?: number;
                message?: string;
                errors?: Record<string, string[]>;
            } | null;

            if (!resp.ok) {
                const err = body?.errors ? Object.values(body.errors).flat()[0] : body?.message;
                setAudioError(err ?? 'Audio tidak dapat diputar lagi.');
                return;
            }
            setAudioCounts((prev) => ({
                ...prev,
                [q.student_answer_id]: body?.audio_play_count ?? currentCount + 1,
            }));
            void audioRef.current?.play();
        } catch {
            setAudioError('Koneksi gagal saat verifikasi batas putar audio.');
        }
    }

    async function handleFinishExam() {
        setFinishing(true);
        setFinishError(null);

        const flushed = await flushPendingQueue();
        if (!flushed) {
            setFinishError('Masih ada jawaban yang gagal tersimpan (offline). Tunggu koneksi stabil.');
            setFinishing(false);
            return;
        }

        try {
            const resp = await fetch('/api/exam/finish', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': readXsrfToken(),
                },
                body: JSON.stringify({ schedule_id: examMeta.schedule_id }),
            });

            const body = (await resp.json().catch(() => null)) as {
                redirect_url?: string;
                message?: string;
                errors?: Record<string, string[]>;
            } | null;

            if (!resp.ok) {
                const firstErr = body?.errors ? Object.values(body.errors).flat()[0] : undefined;
                throw new Error(firstErr ?? body?.message ?? 'Ujian belum bisa diselesaikan saat ini.');
            }

            localStorage.removeItem(storageKey);
            router.visit(body?.redirect_url ?? `/exam/schedules/${examMeta.schedule_id}/result`);
        } catch (err) {
            setFinishError(err instanceof Error ? err.message : 'Gagal menyelesaikan ujian.');
            setFinishOpen(false);
        } finally {
            setFinishing(false);
        }
    }

    function renderQuestionOptions(q: QuestionItem) {
        const isDoubtful = currentDraft?.is_doubtful ?? false;

        if (q.question_type === 1 || q.question_type === 3) {
            const gridCols = q.layout === 2 ? 'grid-cols-1 md:grid-cols-2' : 'grid-cols-1';
            return (
                <div className={`grid gap-2.5 ${gridCols}`}>
                    {q.options.map((opt, idx) => {
                        const selected = currentPayload.option_id === opt.id;
                        return (
                            <button
                                key={opt.id}
                                type="button"
                                onClick={() =>
                                    updateDraft(q.student_answer_id, JSON.stringify({ option_id: opt.id }), isDoubtful)
                                }
                                className={`flex items-start gap-3 rounded-xl border p-3.5 text-left transition ${
                                    selected
                                        ? 'border-[#54A042] bg-[#EAF4E7] ring-1 ring-[#54A042]'
                                        : 'border-[#DCE2DA] bg-white hover:bg-[#F7F8F6]'
                                }`}
                            >
                                <span
                                    className={`flex h-7 w-7 shrink-0 items-center justify-center rounded-full font-mono text-xs font-bold ${
                                        selected
                                            ? 'bg-[#54A042] text-white'
                                            : 'border border-[#DCE2DA] bg-[#EEF2ED] text-[#182019]'
                                    }`}
                                >
                                    {String.fromCharCode(65 + idx)}
                                </span>
                                <div className="min-w-0 flex-1 pt-0.5 text-sm">
                                    <RichQuestionRenderer html={opt.option_html} isRtl={q.is_rtl} />
                                </div>
                            </button>
                        );
                    })}
                </div>
            );
        }

        if (q.question_type === 2) {
            const text = currentPayload.text ?? '';
            return (
                <textarea
                    rows={6}
                    value={text}
                    dir={q.is_rtl ? 'rtl' : 'ltr'}
                    onChange={(e) =>
                        updateDraft(q.student_answer_id, JSON.stringify({ text: e.target.value }), isDoubtful)
                    }
                    placeholder="Tuliskan jawaban uraian Anda secara jelas dan lengkap..."
                    className={`w-full rounded-xl border border-[#DCE2DA] p-4 text-sm focus:border-[#54A042] focus:outline-none ${q.is_rtl ? 'arabic-rtl' : ''}`}
                />
            );
        }

        if (q.question_type === 4) {
            const pickedIds = currentPayload.option_ids ?? [];
            return (
                <div className="space-y-2.5">
                    <p className="text-xs text-[#526055]">Pilih lebih dari satu jawaban yang benar:</p>
                    {q.options.map((opt) => {
                        const checked = pickedIds.includes(opt.id);
                        return (
                            <button
                                key={opt.id}
                                type="button"
                                onClick={() => {
                                    const next = checked
                                        ? pickedIds.filter((id) => id !== opt.id)
                                        : [...pickedIds, opt.id];
                                    updateDraft(q.student_answer_id, JSON.stringify({ option_ids: next }), isDoubtful);
                                }}
                                className={`flex w-full items-start gap-3 rounded-xl border p-3.5 text-left transition ${
                                    checked
                                        ? 'border-[#54A042] bg-[#EAF4E7] ring-1 ring-[#54A042]'
                                        : 'border-[#DCE2DA] bg-white hover:bg-[#F7F8F6]'
                                }`}
                            >
                                <span
                                    className={`mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded border ${
                                        checked
                                            ? 'border-[#54A042] bg-[#54A042] text-white'
                                            : 'border-[#DCE2DA] bg-white'
                                    }`}
                                >
                                    {checked && <Check className="h-3.5 w-3.5" strokeWidth={2.5} />}
                                </span>
                                <div className="min-w-0 flex-1 text-sm">
                                    <RichQuestionRenderer html={opt.option_html} isRtl={q.is_rtl} />
                                </div>
                            </button>
                        );
                    })}
                </div>
            );
        }

        if (q.question_type === 5) {
            const pairs = currentPayload.pairs ?? {};
            return (
                <div className="space-y-2.5">
                    {q.options.map((opt, idx) => (
                        <div
                            key={opt.id}
                            className="grid grid-cols-1 items-center gap-3 rounded-xl border border-[#DCE2DA] bg-white p-3 sm:grid-cols-[1fr_240px]"
                        >
                            <div className="flex items-start gap-2 text-sm">
                                <span className="font-mono text-xs font-bold text-[#526055]">{idx + 1}.</span>
                                <RichQuestionRenderer html={opt.option_html} isRtl={q.is_rtl} />
                            </div>
                            <select
                                value={pairs[opt.id] ?? ''}
                                onChange={(e) => {
                                    const nextPairs = { ...pairs, [opt.id]: e.target.value };
                                    updateDraft(q.student_answer_id, JSON.stringify({ pairs: nextPairs }), isDoubtful);
                                }}
                                className="h-9 rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] px-2.5 text-xs font-semibold text-[#182019]"
                            >
                                <option value="">-- Pilih Pasangan --</option>
                                {q.pair_choices.map((choice, cIdx) => (
                                    <option key={cIdx} value={choice}>
                                        {choice}
                                    </option>
                                ))}
                            </select>
                        </div>
                    ))}
                </div>
            );
        }

        if (q.question_type === 6) {
            const text = currentPayload.text ?? '';
            return (
                <div>
                    <label className="mb-1.5 block text-xs font-semibold text-[#526055]">Jawaban Singkat</label>
                    <input
                        type="text"
                        value={text}
                        dir={q.is_rtl ? 'rtl' : 'ltr'}
                        onChange={(e) =>
                            updateDraft(q.student_answer_id, JSON.stringify({ text: e.target.value }), isDoubtful)
                        }
                        placeholder="Ketik jawaban singkat dengan tepat..."
                        className="h-11 w-full max-w-md rounded-xl border border-[#DCE2DA] px-4 text-sm focus:border-[#54A042] focus:outline-none"
                    />
                </div>
            );
        }

        if (q.question_type === 7) {
            const currentOrder =
                currentPayload.order && currentPayload.order.length === q.options.length
                    ? currentPayload.order
                    : q.options.map((o) => o.id);
            const optMap = Object.fromEntries(q.options.map((o) => [o.id, o]));

            function moveOrder(index: number, delta: -1 | 1) {
                const target = index + delta;
                if (target < 0 || target >= currentOrder.length) return;
                const copy = [...currentOrder];
                const a = copy[index];
                const b = copy[target];
                if (!a || !b) return;
                copy[index] = b;
                copy[target] = a;
                updateDraft(q.student_answer_id, JSON.stringify({ order: copy }), isDoubtful);
            }

            return (
                <div className="space-y-2">
                    <p className="text-xs text-[#526055]">Susun urutan dari nomor #1 hingga akhir:</p>
                    {currentOrder.map((oid, idx) => {
                        const opt = optMap[oid];
                        if (!opt) return null;
                        return (
                            <div
                                key={oid}
                                className="flex items-center gap-3 rounded-xl border border-[#DCE2DA] bg-white p-3"
                            >
                                <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-[#EAF4E7] font-mono text-xs font-bold text-[#2E6B20]">
                                    {idx + 1}
                                </span>
                                <div className="min-w-0 flex-1 text-sm">
                                    <RichQuestionRenderer html={opt.option_html} isRtl={q.is_rtl} />
                                </div>
                                <div className="flex gap-1">
                                    <button
                                        type="button"
                                        disabled={idx === 0}
                                        onClick={() => moveOrder(idx, -1)}
                                        className="flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] hover:bg-[#EEF2ED] disabled:opacity-40"
                                    >
                                        <ArrowUp className="h-3.5 w-3.5" />
                                    </button>
                                    <button
                                        type="button"
                                        disabled={idx === currentOrder.length - 1}
                                        onClick={() => moveOrder(idx, 1)}
                                        className="flex h-8 w-8 items-center justify-center rounded-lg border border-[#DCE2DA] hover:bg-[#EEF2ED] disabled:opacity-40"
                                    >
                                        <ArrowDown className="h-3.5 w-3.5" />
                                    </button>
                                </div>
                            </div>
                        );
                    })}
                </div>
            );
        }

        if (q.question_type === 8 || q.question_type === 9) {
            const selectedId = currentPayload.option_id;
            const argument = currentPayload.argument ?? '';
            return (
                <div className="space-y-3">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        {q.options.map((opt) => {
                            const selected = selectedId === opt.id;
                            return (
                                <button
                                    key={opt.id}
                                    type="button"
                                    onClick={() =>
                                        updateDraft(
                                            q.student_answer_id,
                                            JSON.stringify(
                                                q.question_type === 9
                                                    ? { option_id: opt.id, argument }
                                                    : { option_id: opt.id },
                                            ),
                                            isDoubtful,
                                        )
                                    }
                                    className={`flex items-center justify-between rounded-xl border px-4 py-3 text-sm font-semibold transition ${
                                        selected
                                            ? 'border-[#54A042] bg-[#EAF4E7] text-[#2E6B20] ring-1 ring-[#54A042]'
                                            : 'border-[#DCE2DA] bg-white text-[#182019] hover:bg-[#F7F8F6]'
                                    }`}
                                >
                                    <RichQuestionRenderer html={opt.option_html} isRtl={q.is_rtl} />
                                    {selected && <CheckCircle2 className="h-4 w-4 text-[#54A042]" />}
                                </button>
                            );
                        })}
                    </div>

                    {q.question_type === 9 && (
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold text-[#526055]">
                                Alasan / Argumen Anda (Wajib diisi)
                            </label>
                            <textarea
                                rows={4}
                                value={argument}
                                onChange={(e) =>
                                    updateDraft(
                                        q.student_answer_id,
                                        JSON.stringify({ option_id: selectedId ?? '', argument: e.target.value }),
                                        isDoubtful,
                                    )
                                }
                                placeholder="Tuliskan alasan mengapa Anda memilih sikap tersebut..."
                                className="w-full rounded-xl border border-[#DCE2DA] p-3 text-sm focus:border-[#54A042] focus:outline-none"
                            />
                        </div>
                    )}
                </div>
            );
        }

        return null;
    }

    return (
        <div
            onCopy={(e) => e.preventDefault()}
            onCut={(e) => e.preventDefault()}
            onContextMenu={(e) => e.preventDefault()}
            className="min-h-[100dvh] select-none bg-[#F7F8F6] text-[#182019]"
        >
            <Head title={`Ujian ${examMeta.schedule_alias}`} />

            <header className="sticky top-0 z-20 flex h-16 items-center justify-between gap-3 border-b border-[#DCE2DA] bg-white px-4 sm:px-6">
                <div className="flex min-w-0 items-center gap-3">
                    <SchoolLogo
                        logoPath={props.school.logo_path}
                        schoolName={props.school.school_name}
                        size="sm"
                        variant="on-light"
                    />
                    <div className="min-w-0">
                        <div className="truncate font-mono text-xs font-bold text-[#2E6B20]">
                            {examMeta.schedule_alias}
                        </div>
                        <div className="truncate text-xs text-[#526055]">
                            {student.name} ({student.exam_number})
                        </div>
                    </div>
                </div>

                <div className="flex items-center gap-2.5">
                    {syncState === 'offline' ? (
                        <StatusBadge tone="amber">
                            <CloudOff className="h-3.5 w-3.5" />
                            Offline — Antrean Lokal
                        </StatusBadge>
                    ) : syncState === 'saving' ? (
                        <StatusBadge tone="neutral">Menyimpan...</StatusBadge>
                    ) : (
                        <StatusBadge tone="emerald">
                            <Wifi className="h-3.5 w-3.5" />
                            Tersimpan
                        </StatusBadge>
                    )}

                    <div
                        className={`inline-flex h-9 items-center gap-1.5 rounded-lg border px-3 font-mono text-sm font-bold tabular-nums ${
                            remainingSeconds <= 300
                                ? 'border-[#F8CACA] bg-[#FDECEC] text-[#C82828]'
                                : 'border-[#DCE2DA] bg-[#EEF2ED] text-[#182019]'
                        }`}
                    >
                        <Clock className="h-4 w-4" strokeWidth={1.75} />
                        {formatCountdown(remainingSeconds)}
                    </div>

                    <button
                        type="button"
                        onClick={() => void document.documentElement.requestFullscreen?.()}
                        title="Layar Penuh"
                        className="hidden h-9 w-9 items-center justify-center rounded-lg border border-[#DCE2DA] text-[#526055] hover:bg-[#EEF2ED] sm:inline-flex"
                    >
                        <Maximize2 className="h-4 w-4" />
                    </button>
                </div>
            </header>

            {cheatWarning && (
                <div className="mx-auto mt-3 flex max-w-6xl items-center justify-between gap-2 rounded-xl border border-[#F8CACA] bg-[#FDECEC] px-4 py-2.5 text-xs font-semibold text-[#961B1B] sm:px-6">
                    <span className="flex items-center gap-2">
                        <AlertTriangle className="h-4 w-4 shrink-0" />
                        {cheatWarning}
                    </span>
                    <button type="button" onClick={() => setCheatWarning(null)} className="underline">
                        Mengerti
                    </button>
                </div>
            )}

            {finishError && (
                <div className="mx-auto mt-3 max-w-6xl rounded-xl border border-[#F8CACA] bg-[#FDECEC] px-4 py-2.5 text-xs font-semibold text-[#961B1B]">
                    {finishError}
                </div>
            )}

            <main className="mx-auto grid max-w-6xl grid-cols-1 gap-5 px-4 py-5 sm:px-6 lg:grid-cols-[1fr_290px]">
                {/* Active Question Card */}
                {currentQuestion ? (
                    <section className="flex flex-col justify-between rounded-xl border border-[#DCE2DA] bg-white p-5 sm:p-6">
                        <div className="space-y-5">
                            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#DCE2DA] pb-3.5">
                                <div className="flex items-center gap-2">
                                    <span className="rounded-lg bg-[#54A042] px-3 py-1 font-mono text-xs font-bold text-white">
                                        SOAL NO. {currentQuestion.display_order}
                                    </span>
                                    <span className="text-xs font-medium text-[#526055]">
                                        dari {questions.length} butir
                                    </span>
                                </div>

                                <button
                                    type="button"
                                    onClick={() =>
                                        updateDraft(
                                            currentQuestion.student_answer_id,
                                            currentDraft?.answer_payload ?? null,
                                            !(currentDraft?.is_doubtful ?? false),
                                        )
                                    }
                                    className={`inline-flex h-8 items-center gap-1.5 rounded-lg border px-3 text-xs font-semibold transition ${
                                        currentDraft?.is_doubtful
                                            ? 'border-[#D97706] bg-[#FEF3C7] text-[#92400E]'
                                            : 'border-[#DCE2DA] bg-white text-[#526055] hover:bg-[#EEF2ED]'
                                    }`}
                                >
                                    <Flag className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    {currentDraft?.is_doubtful ? 'Ragu-Ragu Aktif' : 'Tandai Ragu-Ragu'}
                                </button>
                            </div>

                            {currentQuestion.audio_path && (
                                <div className="rounded-xl border border-[#CFE3C9] bg-[#EAF4E7] p-4">
                                    <div className="flex flex-wrap items-center justify-between gap-3">
                                        <div className="flex items-center gap-2 text-xs font-semibold text-[#2E6B20]">
                                            <Headphones className="h-4 w-4" strokeWidth={1.75} />
                                            <span>Audio Listening</span>
                                            <StatusBadge tone="emerald">
                                                Diputar: {audioCounts[currentQuestion.student_answer_id] ?? 0} /{' '}
                                                {currentQuestion.max_audio_plays === 0
                                                    ? 'Tak Terbatas'
                                                    : `${currentQuestion.max_audio_plays}x`}
                                            </StatusBadge>
                                        </div>
                                        <button
                                            type="button"
                                            onClick={() => void handleAudioPlayClick(currentQuestion)}
                                            className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-[#54A042] px-3 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                        >
                                            <Volume2 className="h-3.5 w-3.5" />
                                            Putar Audio
                                        </button>
                                    </div>
                                    <audio ref={audioRef} src={currentQuestion.audio_path} className="mt-2.5 w-full" />
                                    {audioError && (
                                        <p className="mt-2 text-xs font-semibold text-[#C82828]">{audioError}</p>
                                    )}
                                </div>
                            )}

                            {/* Layout 4 side-by-side stimulus OR standard top-to-bottom */}
                            <div
                                className={
                                    currentQuestion.layout === 4 && currentQuestion.reference_html
                                        ? 'grid grid-cols-1 gap-5 md:grid-cols-2'
                                        : 'space-y-4'
                                }
                            >
                                {currentQuestion.reference_html && (
                                    <div className="rounded-xl border border-[#DCE2DA] bg-[#F7F8F6] p-4 text-sm">
                                        <div className="mb-2 text-[11px] font-bold uppercase tracking-wide text-[#526055]">
                                            Wacana / Stimulus
                                        </div>
                                        <RichQuestionRenderer
                                            html={currentQuestion.reference_html}
                                            isRtl={currentQuestion.is_rtl}
                                        />
                                    </div>
                                )}

                                <div className="space-y-4">
                                    <div className="text-[15px]">
                                        <RichQuestionRenderer
                                            html={currentQuestion.prompt_html}
                                            isRtl={currentQuestion.is_rtl}
                                        />
                                    </div>
                                    {renderQuestionOptions(currentQuestion)}
                                </div>
                            </div>
                        </div>

                        <div className="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-[#DCE2DA] pt-4">
                            <button
                                type="button"
                                disabled={currentIndex === 0}
                                onClick={() => setCurrentIndex((i) => Math.max(0, i - 1))}
                                className="inline-flex h-10 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-4 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED] disabled:opacity-40"
                            >
                                <ChevronLeft className="h-4 w-4" />
                                Sebelumnya
                            </button>

                            {currentIndex < questions.length - 1 ? (
                                <button
                                    type="button"
                                    onClick={() => setCurrentIndex((i) => Math.min(questions.length - 1, i + 1))}
                                    className="inline-flex h-10 items-center gap-1.5 rounded-lg bg-[#54A042] px-5 text-xs font-semibold text-white hover:bg-[#3F7F30]"
                                >
                                    Soal Berikutnya
                                    <ChevronRight className="h-4 w-4" />
                                </button>
                            ) : (
                                <button
                                    type="button"
                                    onClick={() => setFinishOpen(true)}
                                    className="inline-flex h-10 items-center gap-1.5 rounded-lg bg-[#2E6B20] px-5 text-xs font-semibold text-white hover:bg-[#182019]"
                                >
                                    <Send className="h-3.5 w-3.5" />
                                    Selesaikan Ujian
                                </button>
                            )}
                        </div>
                    </section>
                ) : (
                    <div className="rounded-xl border border-[#DCE2DA] bg-white p-10 text-center text-sm text-[#526055]">
                        Tidak ada butir soal pada paket ujian ini. Hubungi proktor ruangan.
                    </div>
                )}

                {/* Right Question Navigator Panel */}
                <aside className="flex flex-col justify-between gap-4 rounded-xl border border-[#DCE2DA] bg-white p-4">
                    <div className="space-y-4">
                        <div className="border-b border-[#DCE2DA] pb-3">
                            <h2 className="text-xs font-bold uppercase tracking-wide text-[#182019]">Navigasi Soal</h2>
                            <p className="mt-0.5 text-xs text-[#526055]">
                                Terjawab: <strong className="font-mono">{answeredCount}</strong> / {questions.length}
                                {tabLeaves > 0 && ` • Tab: ${tabLeaves}/${examMeta.max_tab_leaves}`}
                            </p>
                        </div>

                        <div className="grid grid-cols-5 gap-2">
                            {questions.map((q, idx) => {
                                const draft = drafts[q.student_answer_id];
                                const answered = hasAnswerContent(q.question_type, draft?.answer_payload ?? null);
                                const doubtful = draft?.is_doubtful ?? false;
                                const active = idx === currentIndex;

                                let tileClass = 'border-[#DCE2DA] bg-[#EEF2ED] text-[#182019]';
                                if (doubtful) {
                                    tileClass = 'border-[#D97706] bg-[#FEF3C7] text-[#92400E]';
                                } else if (answered) {
                                    tileClass = 'border-[#54A042] bg-[#54A042] text-white';
                                }

                                return (
                                    <button
                                        key={q.student_answer_id}
                                        type="button"
                                        onClick={() => setCurrentIndex(idx)}
                                        className={`h-9 rounded-lg border font-mono text-xs font-bold transition ${tileClass} ${
                                            active ? 'ring-2 ring-[#182019] ring-offset-1' : ''
                                        }`}
                                    >
                                        {q.display_order}
                                    </button>
                                );
                            })}
                        </div>

                        <div className="space-y-1 border-t border-[#DCE2DA] pt-3 text-[11px] text-[#526055]">
                            <div className="flex items-center gap-2">
                                <span className="h-3 w-3 rounded bg-[#54A042]" /> Hijau: Sudah dijawab
                            </div>
                            <div className="flex items-center gap-2">
                                <span className="h-3 w-3 rounded border border-[#D97706] bg-[#FEF3C7]" /> Kuning:
                                Ragu-ragu
                            </div>
                            <div className="flex items-center gap-2">
                                <span className="h-3 w-3 rounded border border-[#DCE2DA] bg-[#EEF2ED]" /> Abu: Belum
                                dijawab
                            </div>
                        </div>
                    </div>

                    <button
                        type="button"
                        onClick={() => setFinishOpen(true)}
                        className="inline-flex h-10 w-full items-center justify-center gap-1.5 rounded-lg border border-[#54A042] bg-[#EAF4E7] text-xs font-bold text-[#2E6B20] transition hover:bg-[#54A042] hover:text-white"
                    >
                        <Send className="h-3.5 w-3.5" />
                        Kumpulkan Ujian
                    </button>
                </aside>
            </main>

            <ConfirmDialog
                open={finishOpen}
                onClose={() => setFinishOpen(false)}
                onConfirm={() => void handleFinishExam()}
                processing={finishing}
                confirmLabel="Ya, Kumpulkan Ujian"
                title="Selesaikan & Kumpulkan Ujian"
                message={
                    examMeta.min_test_minutes > 0 && elapsedMinutes < examMeta.min_test_minutes
                        ? `Waktu minimal pengerjaan adalah ${examMeta.min_test_minutes} menit (berjalan ${elapsedMinutes} menit). Anda masih harus menunggu sebelum mengumpulkan.`
                        : `Anda telah menjawab ${answeredCount} dari ${questions.length} soal. Jawaban yang sudah dikumpulkan tidak dapat diubah kembali.`
                }
            />
        </div>
    );
}
