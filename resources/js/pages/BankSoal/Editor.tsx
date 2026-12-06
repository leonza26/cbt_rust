import { Head, Link, router } from '@inertiajs/react';
import {
    ArrowDown,
    ArrowUp,
    Bold,
    BookOpen,
    Check,
    Copy,
    FileUp,
    Headphones,
    ImagePlus,
    Italic,
    Languages,
    List,
    Lock,
    LockOpen,
    Plus,
    Search,
    Sigma,
    Trash2,
    X,
} from 'lucide-react';
import { useEffect, useMemo, useRef, useState, type FormEvent } from 'react';

import { BankSoalImportModal } from '@/components/BankSoalImportModal';
import { ConfirmDialog } from '@/components/ConfirmDialog';
import { MediaPickerModal, type MediaFileItem } from '@/components/MediaPickerModal';
import { RichQuestionRenderer } from '@/components/RichQuestionRenderer';
import { StatusBadge } from '@/components/StatusBadge';
import { StaffLayout } from '@/layouts/StaffLayout';

interface OptionItem {
    id: string;
    sort_order: number;
    option_html: string;
    is_correct: boolean;
    meta_json: {
        pair?: string;
        correct_order?: number;
        require_argument?: boolean;
    } | null;
}

interface QuestionItem {
    id: string;
    question_type: number;
    layout: number;
    case_sensitive: boolean;
    is_rtl: boolean;
    prompt_html: string;
    reference_html: string | null;
    audio_path: string | null;
    max_audio_plays: number;
    direction: string;
    options: OptionItem[];
}

interface BankDetail {
    id: string;
    code: string;
    subject_code: string;
    subject_name: string;
    directory_id: string;
    directory_name: string;
    is_locked: boolean;
    option_count_pg: number;
    option_count_listening: number;
    quota_pg: number;
    quota_listening: number;
    quota_essay: number;
    quota_pg_complex: number;
    quota_short_answer: number;
    quota_matching: number;
    quota_ordering: number;
    quota_true_false: number;
    quota_agree_disagree: number;
    weights: Record<string, number>;
    type_counts: Record<string, number>;
}

interface EditorProps {
    bank: BankDetail;
    questions: QuestionItem[];
    mediaFiles: MediaFileItem[];
}

interface OptionDraft {
    option_html: string;
    is_correct: boolean;
    pair_text: string;
    correct_order: number;
    require_argument: boolean;
}

const QUESTION_TYPE_LABELS: Record<number, string> = {
    1: '1. Pilihan Ganda',
    2: '2. Esai / Uraian',
    3: '3. Listening Audio',
    4: '4. PG Kompleks',
    5: '5. Menjodohkan',
    6: '6. Isian Singkat',
    7: '7. Mengurutkan',
    8: '8. Benar / Salah',
    9: '9. Setuju / Tidak + Argumen',
};

const QUESTION_TYPE_SHORT: Record<number, string> = {
    1: 'PG',
    2: 'Esai',
    3: 'List',
    4: 'PG-K',
    5: 'Jodoh',
    6: 'Isian',
    7: 'Urut',
    8: 'B/S',
    9: 'Setuju',
};

const LAYOUT_LABELS: Record<number, string> = {
    1: 'Kebawah Standard',
    2: 'Jawaban 2 Kolom',
    3: 'Kebawah Tabel',
    4: 'Kiri-Kanan Stimulus',
};

function stripHtml(html: string): string {
    return html
        .replace(/<[^>]+>/g, ' ')
        .replace(/\s+/g, ' ')
        .trim();
}

function buildDefaultOptions(type: number, countPg: number, countListening: number): OptionDraft[] {
    if (type === 1 || type === 3 || type === 4) {
        const count = type === 3 ? countListening : countPg;
        return Array.from({ length: Math.max(2, count) }, (_, i) => ({
            option_html: '',
            is_correct: i === 0 && type !== 4,
            pair_text: '',
            correct_order: i + 1,
            require_argument: false,
        }));
    }
    if (type === 5 || type === 7) {
        return Array.from({ length: 3 }, (_, i) => ({
            option_html: '',
            is_correct: true,
            pair_text: '',
            correct_order: i + 1,
            require_argument: false,
        }));
    }
    if (type === 6) {
        return [{ option_html: '', is_correct: true, pair_text: '', correct_order: 1, require_argument: false }];
    }
    if (type === 8) {
        return [
            { option_html: 'Benar', is_correct: true, pair_text: '', correct_order: 1, require_argument: false },
            { option_html: 'Salah', is_correct: false, pair_text: '', correct_order: 2, require_argument: false },
        ];
    }
    if (type === 9) {
        return [
            { option_html: 'Setuju', is_correct: true, pair_text: '', correct_order: 1, require_argument: true },
            { option_html: 'Tidak Setuju', is_correct: false, pair_text: '', correct_order: 2, require_argument: true },
        ];
    }
    return [];
}

function toOptionDrafts(q: QuestionItem): OptionDraft[] {
    return q.options.map((o, idx) => ({
        option_html: o.option_html,
        is_correct: o.is_correct,
        pair_text: o.meta_json?.pair ?? '',
        correct_order: o.meta_json?.correct_order ?? idx + 1,
        require_argument: o.meta_json?.require_argument ?? q.question_type === 9,
    }));
}

export default function QuestionEditor({ bank, questions, mediaFiles }: EditorProps) {
    const [search, setSearch] = useState('');
    const [typeFilter, setTypeFilter] = useState<string>('all');
    const [selectedId, setSelectedId] = useState<string | null>(questions[0]?.id ?? null);

    const [questionType, setQuestionType] = useState<number>(1);
    const [layout, setLayout] = useState<number>(1);
    const [isRtl, setIsRtl] = useState<boolean>(false);
    const [caseSensitive, setCaseSensitive] = useState<boolean>(false);
    const [promptHtml, setPromptHtml] = useState<string>('');
    const [referenceHtml, setReferenceHtml] = useState<string>('');
    const [showReference, setShowReference] = useState<boolean>(false);
    const [audioPath, setAudioPath] = useState<string>('');
    const [maxAudioPlays, setMaxAudioPlays] = useState<number>(0);
    const [options, setOptions] = useState<OptionDraft[]>(() =>
        buildDefaultOptions(1, bank.option_count_pg, bank.option_count_listening),
    );
    const [showAudioPanel, setShowAudioPanel] = useState<boolean>(false);

    const [saving, setSaving] = useState(false);
    const [formError, setFormError] = useState<string | null>(null);
    const [importOpen, setImportOpen] = useState(false);
    const [mediaPicker, setMediaPicker] = useState<{
        open: boolean;
        kind: 'image' | 'audio';
        targetOptionIdx: number | null;
    }>({ open: false, kind: 'image', targetOptionIdx: null });
    const [deleteTarget, setDeleteTarget] = useState<QuestionItem | null>(null);
    const [deleting, setDeleting] = useState(false);

    const promptTextareaRef = useRef<HTMLTextAreaElement | null>(null);

    const selectedQuestion = useMemo(() => questions.find((q) => q.id === selectedId) ?? null, [questions, selectedId]);

    const filteredQuestions = useMemo(() => {
        const needle = search.trim().toLowerCase();
        return questions.filter((q) => {
            if (typeFilter !== 'all' && String(q.question_type) !== typeFilter) return false;
            if (!needle) return true;
            return stripHtml(q.prompt_html).toLowerCase().includes(needle);
        });
    }, [questions, search, typeFilter]);

    useEffect(() => {
        if (selectedQuestion) {
            setQuestionType(selectedQuestion.question_type);
            setLayout(selectedQuestion.layout);
            setIsRtl(selectedQuestion.is_rtl);
            setCaseSensitive(selectedQuestion.case_sensitive);
            setPromptHtml(selectedQuestion.prompt_html);
            setReferenceHtml(selectedQuestion.reference_html ?? '');
            setShowReference(Boolean(selectedQuestion.reference_html));
            setAudioPath(selectedQuestion.audio_path ?? '');
            setMaxAudioPlays(selectedQuestion.max_audio_plays);
            setShowAudioPanel(selectedQuestion.question_type === 3 || Boolean(selectedQuestion.audio_path));
            setOptions(toOptionDrafts(selectedQuestion));
            setFormError(null);
        }
    }, [selectedQuestion]);

    function startNewQuestion() {
        setSelectedId(null);
        setQuestionType(1);
        setLayout(1);
        setIsRtl(false);
        setCaseSensitive(false);
        setPromptHtml('');
        setReferenceHtml('');
        setShowReference(false);
        setAudioPath('');
        setMaxAudioPlays(0);
        setShowAudioPanel(false);
        setOptions(buildDefaultOptions(1, bank.option_count_pg, bank.option_count_listening));
        setFormError(null);
    }

    function handleTypeChange(nextType: number) {
        setQuestionType(nextType);
        if (nextType === 3) {
            setShowAudioPanel(true);
        }
        if (nextType === 2 || nextType === 8 || nextType === 9 || options.length === 0) {
            setOptions(buildDefaultOptions(nextType, bank.option_count_pg, bank.option_count_listening));
        } else if (nextType === 5 && options.some((o) => !o.pair_text)) {
            setOptions(options.map((o, idx) => ({ ...o, is_correct: true, correct_order: idx + 1 })));
        }
    }

    function insertPromptSnippet(before: string, after = '') {
        const el = promptTextareaRef.current;
        if (!el) {
            setPromptHtml((prev) => `${prev}${before}${after}`);
            return;
        }
        const start = el.selectionStart ?? promptHtml.length;
        const end = el.selectionEnd ?? promptHtml.length;
        const selectedText = promptHtml.slice(start, end) || (after ? 'teks' : '');
        const nextValue = `${promptHtml.slice(0, start)}${before}${selectedText}${after}${promptHtml.slice(end)}`;
        setPromptHtml(nextValue);
        requestAnimationFrame(() => {
            el.focus();
        });
    }

    function handleMediaSelected(file: MediaFileItem) {
        if (mediaPicker.kind === 'audio') {
            setAudioPath(file.url);
            setShowAudioPanel(true);
            return;
        }
        const imgTag = `<img src="${file.url}" alt="${file.filename}" />`;
        if (mediaPicker.targetOptionIdx !== null) {
            const idx = mediaPicker.targetOptionIdx;
            setOptions((prev) =>
                prev.map((opt, i) =>
                    i === idx ? { ...opt, option_html: `${opt.option_html} ${imgTag}`.trim() } : opt,
                ),
            );
        } else {
            insertPromptSnippet(`\n${imgTag}\n`);
        }
    }

    function moveOrderOption(index: number, direction: -1 | 1) {
        const target = index + direction;
        if (target < 0 || target >= options.length) return;
        const copy = [...options];
        const current = copy[index];
        const swapWith = copy[target];
        if (!current || !swapWith) return;
        copy[index] = swapWith;
        copy[target] = current;
        setOptions(copy.map((item, idx) => ({ ...item, correct_order: idx + 1 })));
    }

    function handleSave(event: FormEvent) {
        event.preventDefault();
        if (bank.is_locked) return;

        setSaving(true);
        setFormError(null);

        const payload = {
            question_type: questionType,
            layout,
            case_sensitive: caseSensitive,
            is_rtl: isRtl,
            prompt_html: promptHtml,
            reference_html: showReference && referenceHtml.trim() ? referenceHtml : null,
            audio_path: audioPath.trim() ? audioPath.trim() : null,
            max_audio_plays: maxAudioPlays,
            direction: isRtl ? 'rtl' : 'ltr',
            options: options.map((o, idx) => ({
                option_html: o.option_html,
                is_correct: o.is_correct,
                pair_text: questionType === 5 ? o.pair_text : null,
                correct_order: questionType === 7 ? idx + 1 : null,
                require_argument: questionType === 9,
            })),
        };

        const callbacks = {
            preserveScroll: true,
            onError: (errors: Record<string, string>) => {
                const first = Object.values(errors)[0];
                setFormError(first ?? 'Periksa kembali isian pertanyaan dan opsi jawaban.');
            },
            onFinish: () => setSaving(false),
        };

        if (selectedQuestion) {
            router.put(`/question-banks/${bank.id}/questions/${selectedQuestion.id}`, payload, callbacks);
        } else {
            router.post(`/question-banks/${bank.id}/questions`, payload, {
                ...callbacks,
                onSuccess: () => startNewQuestion(),
            });
        }
    }

    function handleDeleteConfirm() {
        if (!deleteTarget) return;
        setDeleting(true);
        router.delete(`/question-banks/${bank.id}/questions/${deleteTarget.id}`, {
            preserveScroll: true,
            onSuccess: () => {
                if (selectedId === deleteTarget.id) {
                    startNewQuestion();
                }
            },
            onFinish: () => {
                setDeleting(false);
                setDeleteTarget(null);
            },
        });
    }

    return (
        <StaffLayout title={`Editor Soal — ${bank.code}`}>
            <Head title={`Editor Soal ${bank.code}`} />

            <div className="mb-4 rounded-xl border border-[#DCE2DA] bg-white p-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div className="flex flex-wrap items-center gap-2 text-xs">
                        <Link href="/question-banks" className="font-semibold text-[#526055] hover:text-[#182019]">
                            Bank Soal
                        </Link>
                        <span className="text-[#526055]">/</span>
                        <span className="font-mono font-bold text-[#182019]">{bank.code}</span>
                        <StatusBadge tone={bank.is_locked ? 'amber' : 'emerald'}>
                            {bank.is_locked ? 'Terkunci' : 'Terbuka'}
                        </StatusBadge>
                    </div>

                    <div className="flex flex-wrap items-center gap-2">
                        <button
                            type="button"
                            onClick={() =>
                                router.post(`/question-banks/${bank.id}/toggle-lock`, {}, { preserveScroll: true })
                            }
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] transition hover:bg-[#EEF2ED]"
                        >
                            {bank.is_locked ? (
                                <>
                                    <LockOpen className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Buka Kunci
                                </>
                            ) : (
                                <>
                                    <Lock className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Kunci Bank Soal
                                </>
                            )}
                        </button>
                        <button
                            type="button"
                            onClick={() => setImportOpen(true)}
                            disabled={bank.is_locked}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] transition hover:bg-[#EEF2ED] disabled:opacity-50"
                        >
                            <FileUp className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Import (.docx / Excel / Paste)
                        </button>
                        <button
                            type="button"
                            onClick={() => router.post(`/question-banks/${bank.id}/duplicate`)}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#DCE2DA] bg-white px-3 text-xs font-semibold text-[#182019] transition hover:bg-[#EEF2ED]"
                        >
                            <Copy className="h-3.5 w-3.5" strokeWidth={1.75} />
                            Duplikat
                        </button>
                        <button
                            type="button"
                            onClick={startNewQuestion}
                            disabled={bank.is_locked}
                            className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#54A042] px-3.5 text-xs font-semibold text-white transition hover:bg-[#3F7F30] disabled:opacity-50"
                        >
                            <Plus className="h-4 w-4" strokeWidth={1.75} />
                            Tambah Soal
                        </button>
                    </div>
                </div>

                <div className="mt-3 flex flex-wrap items-center gap-2 border-t border-[#DCE2DA] pt-3 text-xs text-[#526055]">
                    <span className="font-semibold text-[#182019]">Total Tersimpan: {questions.length} soal</span>
                    {Object.entries(bank.type_counts).map(([t, count]) => (
                        <StatusBadge key={t} tone="neutral">
                            {QUESTION_TYPE_SHORT[Number(t)] ?? `Tipe ${t}`}: {count}
                        </StatusBadge>
                    ))}
                </div>
            </div>

            {bank.is_locked && (
                <div className="mb-4 rounded-xl border border-[#FDE68A] bg-[#FEF3C7] px-4 py-3 text-xs font-medium text-[#92400E]">
                    Bank soal ini sedang terkunci untuk menjaga integritas ujian. Buka kunci di kanan atas bila perlu
                    melakukan perubahan.
                </div>
            )}

            <div className="grid grid-cols-1 gap-4 lg:grid-cols-[310px_1fr]">
                {/* Left Question List */}
                <aside className="flex max-h-[78dvh] flex-col overflow-hidden rounded-xl border border-[#DCE2DA] bg-white">
                    <div className="space-y-2 border-b border-[#DCE2DA] p-3">
                        <div className="relative">
                            <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-[#526055]" />
                            <input
                                type="text"
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                placeholder="Cari teks soal..."
                                className="h-8 w-full rounded-lg border border-[#DCE2DA] pr-2.5 pl-8 text-xs focus:border-[#54A042] focus:outline-none"
                            />
                        </div>
                        <select
                            value={typeFilter}
                            onChange={(e) => setTypeFilter(e.target.value)}
                            className="h-8 w-full rounded-lg border border-[#DCE2DA] bg-white px-2.5 text-xs focus:border-[#54A042] focus:outline-none"
                        >
                            <option value="all">Semua Tipe ({questions.length})</option>
                            {Object.entries(QUESTION_TYPE_LABELS).map(([k, label]) => (
                                <option key={k} value={k}>
                                    {label}
                                </option>
                            ))}
                        </select>
                    </div>

                    <div className="flex-1 divide-y divide-[#DCE2DA] overflow-y-auto">
                        {filteredQuestions.length === 0 ? (
                            <p className="p-6 text-center text-xs text-[#526055]">
                                Belum ada butir soal. Buat soal di panel kanan atau gunakan fitur Import.
                            </p>
                        ) : (
                            filteredQuestions.map((q, idx) => {
                                const isActive = selectedId === q.id;
                                return (
                                    <div
                                        key={q.id}
                                        className={`group flex items-start justify-between gap-2 p-3 transition ${
                                            isActive
                                                ? 'border-l-4 border-l-[#54A042] bg-[#EAF4E7]/70'
                                                : 'hover:bg-[#F7F8F6]'
                                        }`}
                                    >
                                        <button
                                            type="button"
                                            onClick={() => setSelectedId(q.id)}
                                            className="min-w-0 flex-1 text-left"
                                        >
                                            <div className="mb-1 flex items-center gap-1.5">
                                                <span className="font-mono text-xs font-bold text-[#182019]">
                                                    #{idx + 1}
                                                </span>
                                                <span
                                                    className={`rounded px-1.5 py-0.5 text-[10px] font-semibold ${
                                                        isActive
                                                            ? 'bg-[#54A042] text-white'
                                                            : 'bg-[#EEF2ED] text-[#526055]'
                                                    }`}
                                                >
                                                    {QUESTION_TYPE_SHORT[q.question_type] ?? q.question_type}
                                                </span>
                                                <span className="rounded border border-[#DCE2DA] bg-white px-1 py-0.5 font-mono text-[10px] text-[#526055]">
                                                    L{q.layout}
                                                </span>
                                                {q.is_rtl && (
                                                    <span className="rounded bg-[#EFF6FF] px-1 py-0.5 text-[10px] font-semibold text-[#1D4ED8]">
                                                        RTL
                                                    </span>
                                                )}
                                            </div>
                                            <p
                                                dir={q.is_rtl ? 'rtl' : 'ltr'}
                                                className="line-clamp-2 text-xs text-[#526055]"
                                            >
                                                {stripHtml(q.prompt_html) || '(Gambar / Rumus)'}
                                            </p>
                                        </button>
                                        {!bank.is_locked && (
                                            <button
                                                type="button"
                                                onClick={() => setDeleteTarget(q)}
                                                title="Hapus soal"
                                                className="rounded p-1 text-[#526055] opacity-0 transition hover:bg-[#FDECEC] hover:text-[#C82828] group-hover:opacity-100"
                                            >
                                                <Trash2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                                            </button>
                                        )}
                                    </div>
                                );
                            })
                        )}
                    </div>
                </aside>

                {/* Right Rich Question Editor */}
                <form onSubmit={handleSave} className="space-y-4 rounded-xl border border-[#DCE2DA] bg-white p-5">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">Tipe Soal</label>
                            <select
                                value={questionType}
                                onChange={(e) => handleTypeChange(Number(e.target.value))}
                                disabled={bank.is_locked}
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-2.5 text-sm focus:border-[#54A042] focus:outline-none"
                            >
                                {Object.entries(QUESTION_TYPE_LABELS).map(([k, label]) => (
                                    <option key={k} value={k}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-semibold text-[#182019]">Layout Tampilan</label>
                            <select
                                value={layout}
                                onChange={(e) => setLayout(Number(e.target.value))}
                                disabled={bank.is_locked}
                                className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-2.5 text-sm focus:border-[#54A042] focus:outline-none"
                            >
                                {Object.entries(LAYOUT_LABELS).map(([k, label]) => (
                                    <option key={k} value={k}>
                                        L{k} — {label}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div className="flex flex-col justify-end gap-1.5">
                            <button
                                type="button"
                                onClick={() => setIsRtl((v) => !v)}
                                disabled={bank.is_locked}
                                className={`inline-flex h-9 items-center justify-between rounded-lg border px-3 text-xs font-semibold transition ${
                                    isRtl
                                        ? 'border-[#54A042] bg-[#EAF4E7] text-[#2E6B20]'
                                        : 'border-[#DCE2DA] bg-white text-[#526055]'
                                }`}
                            >
                                <span className="inline-flex items-center gap-1.5">
                                    <Languages className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Mode Arab (RTL)
                                </span>
                                <span>{isRtl ? 'AKTIF' : 'NONAKTIF'}</span>
                            </button>
                        </div>
                    </div>

                    {questionType === 6 && (
                        <label className="inline-flex items-center gap-2 text-xs font-medium text-[#182019]">
                            <input
                                type="checkbox"
                                checked={caseSensitive}
                                onChange={(e) => setCaseSensitive(e.target.checked)}
                                className="h-4 w-4 accent-[#54A042]"
                            />
                            Wajib cocok huruf besar/kecil (Case-Sensitive)
                        </label>
                    )}

                    {/* Collapsible Audio Listening Controls */}
                    <div className="rounded-lg border border-[#DCE2DA] bg-[#F7F8F6]">
                        <button
                            type="button"
                            onClick={() => setShowAudioPanel((v) => !v)}
                            className="flex w-full items-center justify-between px-3.5 py-2.5 text-xs font-semibold text-[#182019]"
                        >
                            <span className="inline-flex items-center gap-2">
                                <Headphones className="h-4 w-4 text-[#2E6B20]" strokeWidth={1.75} />
                                Audio Listening &amp; Batas Putar
                                {audioPath && <StatusBadge tone="emerald">Terpasang</StatusBadge>}
                            </span>
                            <span className="text-[#526055]">{showAudioPanel ? 'Sembunyikan' : 'Atur'}</span>
                        </button>

                        {showAudioPanel && (
                            <div className="grid grid-cols-1 gap-3 border-t border-[#DCE2DA] bg-white p-3.5 sm:grid-cols-[1fr_180px]">
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-[#182019]">
                                        Sumber File Audio (/media/...)
                                    </label>
                                    <div className="flex gap-2">
                                        <input
                                            type="text"
                                            value={audioPath}
                                            onChange={(e) => setAudioPath(e.target.value)}
                                            placeholder="/media/folder/audio.mp3"
                                            disabled={bank.is_locked}
                                            className="h-9 flex-1 rounded-lg border border-[#DCE2DA] px-3 font-mono text-xs focus:border-[#54A042] focus:outline-none"
                                        />
                                        <button
                                            type="button"
                                            disabled={bank.is_locked}
                                            onClick={() =>
                                                setMediaPicker({ open: true, kind: 'audio', targetOptionIdx: null })
                                            }
                                            className="h-9 rounded-lg border border-[#DCE2DA] bg-[#EEF2ED] px-3 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                                        >
                                            Pilih / Unggah
                                        </button>
                                    </div>
                                    {audioPath && (
                                        <audio controls src={audioPath} className="mt-2 h-8 w-full max-w-md" />
                                    )}
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-[#182019]">
                                        Maksimum Putar
                                    </label>
                                    <select
                                        value={maxAudioPlays}
                                        onChange={(e) => setMaxAudioPlays(Number(e.target.value))}
                                        disabled={bank.is_locked}
                                        className="h-9 w-full rounded-lg border border-[#DCE2DA] bg-white px-2.5 text-xs focus:border-[#54A042] focus:outline-none"
                                    >
                                        <option value={0}>0 (Tak Terbatas)</option>
                                        <option value={1}>Maksimal 1x putar</option>
                                        <option value={2}>Maksimal 2x putar</option>
                                        <option value={3}>Maksimal 3x putar</option>
                                    </select>
                                </div>
                            </div>
                        )}
                    </div>

                    {/* Question Prompt Block + Toolbar */}
                    <div className="space-y-2 rounded-lg border border-[#DCE2DA] p-3.5">
                        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#DCE2DA] pb-2">
                            <span className="text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                Pertanyaan
                            </span>
                            <div className="flex flex-wrap items-center gap-1">
                                <button
                                    type="button"
                                    disabled={bank.is_locked}
                                    onClick={() => insertPromptSnippet('<strong>', '</strong>')}
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] px-2 text-xs font-medium text-[#182019] hover:bg-[#EEF2ED]"
                                >
                                    <Bold className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Tebal
                                </button>
                                <button
                                    type="button"
                                    disabled={bank.is_locked}
                                    onClick={() => insertPromptSnippet('<em>', '</em>')}
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] px-2 text-xs font-medium text-[#182019] hover:bg-[#EEF2ED]"
                                >
                                    <Italic className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Miring
                                </button>
                                <button
                                    type="button"
                                    disabled={bank.is_locked}
                                    onClick={() => insertPromptSnippet('\n<ul><li>', '</li></ul>\n')}
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] px-2 text-xs font-medium text-[#182019] hover:bg-[#EEF2ED]"
                                >
                                    <List className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Daftar
                                </button>
                                <button
                                    type="button"
                                    disabled={bank.is_locked}
                                    onClick={() => insertPromptSnippet('$\\frac{a}{b}$')}
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] px-2 text-xs font-medium text-[#182019] hover:bg-[#EEF2ED]"
                                >
                                    <Sigma className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Rumus KaTeX
                                </button>
                                <button
                                    type="button"
                                    disabled={bank.is_locked}
                                    onClick={() => insertPromptSnippet('<div dir="rtl" class="arabic-rtl">', '</div>')}
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#CFE3C9] bg-[#EAF4E7] px-2 text-xs font-semibold text-[#2E6B20]"
                                >
                                    <Languages className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Teks Arab RTL
                                </button>
                                <button
                                    type="button"
                                    disabled={bank.is_locked}
                                    onClick={() => setMediaPicker({ open: true, kind: 'image', targetOptionIdx: null })}
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] px-2 text-xs font-medium text-[#182019] hover:bg-[#EEF2ED]"
                                >
                                    <ImagePlus className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Sisipkan Gambar WebP
                                </button>
                                <button
                                    type="button"
                                    onClick={() => setShowReference((v) => !v)}
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] px-2 text-xs font-medium text-[#182019] hover:bg-[#EEF2ED]"
                                >
                                    <BookOpen className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    {showReference ? 'Tutup Rujukan' : 'Rujukan / Stimulus'}
                                </button>
                            </div>
                        </div>

                        <textarea
                            ref={promptTextareaRef}
                            rows={4}
                            value={promptHtml}
                            onChange={(e) => setPromptHtml(e.target.value)}
                            disabled={bank.is_locked}
                            dir={isRtl ? 'rtl' : 'ltr'}
                            placeholder="Tulis pertanyaan di sini. Mendukung HTML ringan, rumus KaTeX ($...$ / $$...$$), serta teks Arab."
                            className={`w-full rounded-lg border border-[#DCE2DA] p-3 text-sm focus:border-[#54A042] focus:outline-none ${isRtl ? 'arabic-rtl' : ''}`}
                            required
                        />

                        {showReference && (
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-[#526055]">
                                    {questionType === 2
                                        ? 'Kunci Jawaban Acuan / Rubrik Koreksi Esai'
                                        : 'Teks Rujukan / Stimulus Wacana'}
                                </label>
                                <textarea
                                    rows={3}
                                    value={referenceHtml}
                                    onChange={(e) => setReferenceHtml(e.target.value)}
                                    disabled={bank.is_locked}
                                    placeholder="Masukkan wacana bacaan atau pedoman jawaban..."
                                    className="w-full rounded-lg border border-[#DCE2DA] p-2.5 text-xs focus:border-[#54A042] focus:outline-none"
                                />
                            </div>
                        )}

                        <div className="rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] p-3">
                            <div className="mb-1.5 flex items-center justify-between text-[11px] font-semibold uppercase tracking-wide text-[#526055]">
                                <span>Pratinjau Tampilan Siswa</span>
                                {isRtl && <StatusBadge tone="emerald">RTL Aktif</StatusBadge>}
                            </div>
                            {promptHtml.trim() ? (
                                <RichQuestionRenderer html={promptHtml} isRtl={isRtl} className="text-sm" />
                            ) : (
                                <p className="text-xs italic text-[#526055]">
                                    Pratinjau soal tampil otomatis di sini...
                                </p>
                            )}
                        </div>
                    </div>

                    {/* Dynamic Options Section Adapting to All 9 Types */}
                    <div className="space-y-2.5 rounded-lg border border-[#DCE2DA] p-3.5">
                        <div className="flex items-center justify-between">
                            <span className="text-xs font-semibold uppercase tracking-wide text-[#526055]">
                                {questionType === 2
                                    ? 'Kunci Acuan Esai'
                                    : questionType === 5
                                      ? 'Pasangan Pernyataan (Premis Kiri <-> Kanan)'
                                      : questionType === 6
                                        ? 'Daftar Jawaban Singkat yang Diterima'
                                        : questionType === 7
                                          ? 'Urutan Langkah yang Benar (#1 -> Akhir)'
                                          : 'Opsi & Kunci Jawaban'}
                            </span>

                            {[1, 3, 4, 5, 6, 7].includes(questionType) && !bank.is_locked && (
                                <button
                                    type="button"
                                    onClick={() =>
                                        setOptions((prev) => [
                                            ...prev,
                                            {
                                                option_html: '',
                                                is_correct: questionType >= 5,
                                                pair_text: '',
                                                correct_order: prev.length + 1,
                                                require_argument: false,
                                            },
                                        ])
                                    }
                                    className="inline-flex h-7 items-center gap-1 rounded border border-[#DCE2DA] bg-[#EEF2ED] px-2.5 text-xs font-semibold text-[#182019] hover:bg-[#DCE2DA]"
                                >
                                    <Plus className="h-3.5 w-3.5" strokeWidth={1.75} />
                                    Tambah Baris
                                </button>
                            )}
                        </div>

                        {questionType === 2 && (
                            <p className="rounded-lg border border-[#DCE2DA] bg-[#F7F8F6] p-3 text-xs text-[#526055]">
                                Soal Esai dinilai oleh guru pengampu pada modul Koreksi Esai. Aktifkan{' '}
                                <strong>Rujukan / Stimulus</strong> di atas bila ingin menyimpan rubrik kunci acuan.
                            </p>
                        )}

                        {(questionType === 1 || questionType === 3 || questionType === 4) && (
                            <div className="space-y-2">
                                {options.map((opt, idx) => (
                                    <div
                                        key={idx}
                                        className={`flex flex-wrap items-center gap-2 rounded-lg border p-2 ${
                                            opt.is_correct ? 'border-[#54A042] bg-[#EAF4E7]/70' : 'border-[#DCE2DA]'
                                        }`}
                                    >
                                        <input
                                            type={questionType === 4 ? 'checkbox' : 'radio'}
                                            name="correct-option-key"
                                            checked={opt.is_correct}
                                            disabled={bank.is_locked}
                                            onChange={(e) => {
                                                const checked = e.target.checked;
                                                setOptions((prev) =>
                                                    prev.map((item, i) => {
                                                        if (questionType === 4) {
                                                            return i === idx ? { ...item, is_correct: checked } : item;
                                                        }
                                                        return { ...item, is_correct: i === idx };
                                                    }),
                                                );
                                            }}
                                            className="h-4 w-4 accent-[#54A042]"
                                        />
                                        <span className="w-6 font-mono text-xs font-bold text-[#182019]">
                                            {String.fromCharCode(65 + idx)}
                                        </span>
                                        <input
                                            type="text"
                                            value={opt.option_html}
                                            disabled={bank.is_locked}
                                            dir={isRtl ? 'rtl' : 'ltr'}
                                            onChange={(e) =>
                                                setOptions((prev) =>
                                                    prev.map((item, i) =>
                                                        i === idx ? { ...item, option_html: e.target.value } : item,
                                                    ),
                                                )
                                            }
                                            placeholder={`Isi opsi ${String.fromCharCode(65 + idx)} (teks, $KaTeX$, atau HTML gambar)`}
                                            className="h-8 min-w-[200px] flex-1 rounded border border-[#DCE2DA] bg-white px-2.5 text-sm focus:border-[#54A042] focus:outline-none"
                                        />
                                        {opt.is_correct && <StatusBadge tone="emerald">Kunci</StatusBadge>}
                                        {!bank.is_locked && (
                                            <>
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        setMediaPicker({
                                                            open: true,
                                                            kind: 'image',
                                                            targetOptionIdx: idx,
                                                        })
                                                    }
                                                    title="Sisipkan gambar ke opsi"
                                                    className="rounded border border-[#DCE2DA] bg-white p-1.5 text-[#526055] hover:bg-[#EEF2ED]"
                                                >
                                                    <ImagePlus className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                </button>
                                                {options.length > 2 && (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            setOptions((prev) => prev.filter((_, i) => i !== idx))
                                                        }
                                                        className="rounded p-1.5 text-[#526055] hover:bg-[#FDECEC] hover:text-[#C82828]"
                                                    >
                                                        <X className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    </button>
                                                )}
                                            </>
                                        )}
                                    </div>
                                ))}
                            </div>
                        )}

                        {questionType === 5 && (
                            <div className="space-y-2">
                                {options.map((opt, idx) => (
                                    <div key={idx} className="grid grid-cols-1 gap-2 sm:grid-cols-[1fr_1fr_auto]">
                                        <input
                                            type="text"
                                            value={opt.option_html}
                                            disabled={bank.is_locked}
                                            onChange={(e) =>
                                                setOptions((prev) =>
                                                    prev.map((item, i) =>
                                                        i === idx ? { ...item, option_html: e.target.value } : item,
                                                    ),
                                                )
                                            }
                                            placeholder={`Premis Kiri #${idx + 1}`}
                                            className="h-9 rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                        />
                                        <input
                                            type="text"
                                            value={opt.pair_text}
                                            disabled={bank.is_locked}
                                            onChange={(e) =>
                                                setOptions((prev) =>
                                                    prev.map((item, i) =>
                                                        i === idx ? { ...item, pair_text: e.target.value } : item,
                                                    ),
                                                )
                                            }
                                            placeholder={`Pasangan Kanan #${idx + 1}`}
                                            className="h-9 rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                        />
                                        {options.length > 2 && !bank.is_locked && (
                                            <button
                                                type="button"
                                                onClick={() => setOptions((prev) => prev.filter((_, i) => i !== idx))}
                                                className="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-[#F8CACA] text-[#C82828] hover:bg-[#FDECEC]"
                                            >
                                                <X className="h-4 w-4" strokeWidth={1.75} />
                                            </button>
                                        )}
                                    </div>
                                ))}
                            </div>
                        )}

                        {questionType === 6 && (
                            <div className="space-y-2">
                                {options.map((opt, idx) => (
                                    <div key={idx} className="flex items-center gap-2">
                                        <span className="font-mono text-xs font-semibold text-[#526055]">
                                            Kunci {idx + 1}:
                                        </span>
                                        <input
                                            type="text"
                                            value={opt.option_html}
                                            disabled={bank.is_locked}
                                            onChange={(e) =>
                                                setOptions((prev) =>
                                                    prev.map((item, i) =>
                                                        i === idx
                                                            ? { ...item, option_html: e.target.value, is_correct: true }
                                                            : item,
                                                    ),
                                                )
                                            }
                                            placeholder="Masukkan variasi jawaban tepat..."
                                            className="h-9 flex-1 rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                        />
                                        {options.length > 1 && !bank.is_locked && (
                                            <button
                                                type="button"
                                                onClick={() => setOptions((prev) => prev.filter((_, i) => i !== idx))}
                                                className="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-[#F8CACA] text-[#C82828] hover:bg-[#FDECEC]"
                                            >
                                                <X className="h-4 w-4" strokeWidth={1.75} />
                                            </button>
                                        )}
                                    </div>
                                ))}
                            </div>
                        )}

                        {questionType === 7 && (
                            <div className="space-y-2">
                                {options.map((opt, idx) => (
                                    <div key={idx} className="flex items-center gap-2">
                                        <span className="inline-flex h-7 w-7 items-center justify-center rounded bg-[#EEF2ED] font-mono text-xs font-bold text-[#182019]">
                                            {idx + 1}
                                        </span>
                                        <input
                                            type="text"
                                            value={opt.option_html}
                                            disabled={bank.is_locked}
                                            onChange={(e) =>
                                                setOptions((prev) =>
                                                    prev.map((item, i) =>
                                                        i === idx ? { ...item, option_html: e.target.value } : item,
                                                    ),
                                                )
                                            }
                                            placeholder={`Item urutan ke-${idx + 1}`}
                                            className="h-9 flex-1 rounded-lg border border-[#DCE2DA] px-3 text-sm focus:border-[#54A042] focus:outline-none"
                                        />
                                        {!bank.is_locked && (
                                            <div className="flex gap-1">
                                                <button
                                                    type="button"
                                                    onClick={() => moveOrderOption(idx, -1)}
                                                    disabled={idx === 0}
                                                    className="inline-flex h-8 w-8 items-center justify-center rounded border border-[#DCE2DA] text-[#526055] disabled:opacity-40"
                                                >
                                                    <ArrowUp className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => moveOrderOption(idx, 1)}
                                                    disabled={idx === options.length - 1}
                                                    className="inline-flex h-8 w-8 items-center justify-center rounded border border-[#DCE2DA] text-[#526055] disabled:opacity-40"
                                                >
                                                    <ArrowDown className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                </button>
                                                {options.length > 2 && (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            setOptions((prev) => prev.filter((_, i) => i !== idx))
                                                        }
                                                        className="inline-flex h-8 w-8 items-center justify-center rounded border border-[#F8CACA] text-[#C82828]"
                                                    >
                                                        <X className="h-3.5 w-3.5" strokeWidth={1.75} />
                                                    </button>
                                                )}
                                            </div>
                                        )}
                                    </div>
                                ))}
                            </div>
                        )}

                        {(questionType === 8 || questionType === 9) && (
                            <div className="space-y-2">
                                <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                                    {options.map((opt, idx) => (
                                        <button
                                            key={idx}
                                            type="button"
                                            disabled={bank.is_locked}
                                            onClick={() =>
                                                setOptions((prev) =>
                                                    prev.map((item, i) => ({ ...item, is_correct: i === idx })),
                                                )
                                            }
                                            className={`flex items-center justify-between rounded-lg border px-3.5 py-2.5 text-sm font-semibold transition ${
                                                opt.is_correct
                                                    ? 'border-[#54A042] bg-[#EAF4E7] text-[#2E6B20]'
                                                    : 'border-[#DCE2DA] bg-white text-[#526055]'
                                            }`}
                                        >
                                            <span>{opt.option_html}</span>
                                            {opt.is_correct && <Check className="h-4 w-4" strokeWidth={2} />}
                                        </button>
                                    ))}
                                </div>
                                {questionType === 9 && (
                                    <p className="text-xs text-[#526055]">
                                        Peserta diwajibkan menuliskan alasan / argumen tertulis sebelum menyimpan
                                        jawaban tipe ini.
                                    </p>
                                )}
                            </div>
                        )}
                    </div>

                    {formError && (
                        <div className="rounded-lg border border-[#F8CACA] bg-[#FDECEC] px-3 py-2 text-xs font-medium text-[#961B1B]">
                            {formError}
                        </div>
                    )}

                    <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[#DCE2DA] pt-3">
                        <button
                            type="button"
                            onClick={startNewQuestion}
                            className="h-9 rounded-lg border border-[#DCE2DA] bg-white px-4 text-xs font-semibold text-[#182019] hover:bg-[#EEF2ED]"
                        >
                            {selectedQuestion ? 'Buat Soal Baru' : 'Reset'}
                        </button>

                        <div className="flex items-center gap-2">
                            {selectedQuestion && !bank.is_locked && (
                                <button
                                    type="button"
                                    onClick={() => setDeleteTarget(selectedQuestion)}
                                    className="h-9 rounded-lg border border-[#F8CACA] px-3.5 text-xs font-semibold text-[#C82828] hover:bg-[#FDECEC]"
                                >
                                    Hapus Soal
                                </button>
                            )}
                            <button
                                type="submit"
                                disabled={saving || bank.is_locked}
                                className="h-9 rounded-lg bg-[#54A042] px-5 text-xs font-semibold text-white transition hover:bg-[#3F7F30] disabled:opacity-50"
                            >
                                {saving ? 'Menyimpan...' : selectedQuestion ? 'Perbarui Soal' : 'Simpan Soal Baru'}
                            </button>
                        </div>
                    </div>
                </form>
            </div>

            <MediaPickerModal
                open={mediaPicker.open}
                onClose={() => setMediaPicker((prev) => ({ ...prev, open: false }))}
                directoryId={bank.directory_id}
                directoryName={bank.directory_name}
                kind={mediaPicker.kind}
                files={mediaFiles}
                onSelect={handleMediaSelected}
            />

            <BankSoalImportModal
                open={importOpen}
                onClose={() => setImportOpen(false)}
                bankId={bank.id}
                bankCode={bank.code}
                questionTypeLabels={QUESTION_TYPE_LABELS}
            />

            <ConfirmDialog
                open={deleteTarget !== null}
                onClose={() => setDeleteTarget(null)}
                onConfirm={handleDeleteConfirm}
                processing={deleting}
                title="Hapus Butir Soal"
                message="Butir soal beserta seluruh opsi jawabannya akan dihapus dari bank soal ini. Lanjutkan?"
            />
        </StaffLayout>
    );
}
