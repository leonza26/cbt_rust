import katex from 'katex';
import { useEffect, useRef, useState } from 'react';

import { Modal } from '@/components/Modal';

interface RichQuestionRendererProps {
    html: string;
    isRtl?: boolean;
    className?: string;
}

const DISALLOWED_TAGS = new Set(['SCRIPT', 'STYLE', 'IFRAME', 'OBJECT', 'EMBED', 'FORM', 'INPUT', 'TEXTAREA']);
const MATH_TOKEN_REGEX = /\$\$([\s\S]+?)\$\$|\$([^$\n]+?)\$/g;

function sanitizeNodeTree(root: HTMLElement) {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT);
    const toRemove: Element[] = [];
    const elements: Element[] = [];

    let current = walker.nextNode();
    while (current) {
        if (current instanceof Element) {
            if (DISALLOWED_TAGS.has(current.tagName)) {
                toRemove.push(current);
            } else {
                elements.push(current);
            }
        }
        current = walker.nextNode();
    }

    for (const el of toRemove) {
        el.remove();
    }

    for (const el of elements) {
        for (const attr of Array.from(el.attributes)) {
            const name = attr.name.toLowerCase();
            if (name.startsWith('on')) {
                el.removeAttribute(attr.name);
                continue;
            }
            if ((name === 'src' || name === 'href') && attr.value) {
                const trimmed = attr.value.trim().toLowerCase();
                const safe =
                    trimmed.startsWith('/media/') || trimmed.startsWith('http://') || trimmed.startsWith('https://');
                if (!safe) {
                    el.removeAttribute(attr.name);
                }
            }
        }

        if (el instanceof HTMLImageElement) {
            el.className =
                'my-2 inline-block max-h-72 cursor-zoom-in rounded-lg border border-[#DCE2DA] object-contain';
        }
    }
}

function renderKatexInTextNodes(root: HTMLElement) {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    const textNodes: Text[] = [];
    let current = walker.nextNode();
    while (current) {
        if (current instanceof Text && current.nodeValue && current.nodeValue.includes('$')) {
            textNodes.push(current);
        }
        current = walker.nextNode();
    }

    for (const textNode of textNodes) {
        const value = textNode.nodeValue ?? '';
        MATH_TOKEN_REGEX.lastIndex = 0;
        let lastIndex = 0;
        let match = MATH_TOKEN_REGEX.exec(value);
        if (!match) continue;

        const fragment = document.createDocumentFragment();
        while (match) {
            if (match.index > lastIndex) {
                fragment.append(document.createTextNode(value.slice(lastIndex, match.index)));
            }

            const displayExpr = match[1];
            const inlineExpr = match[2];
            const expr = (displayExpr ?? inlineExpr ?? '').trim();
            const displayMode = displayExpr !== undefined;

            const span = document.createElement(displayMode ? 'div' : 'span');
            span.className = displayMode ? 'my-2 overflow-x-auto text-center' : 'inline-block align-middle';
            if (expr) {
                katex.render(expr, span, {
                    displayMode,
                    throwOnError: false,
                    strict: false,
                });
            } else {
                span.textContent = match[0];
            }
            fragment.append(span);

            lastIndex = match.index + match[0].length;
            match = MATH_TOKEN_REGEX.exec(value);
        }

        if (lastIndex < value.length) {
            fragment.append(document.createTextNode(value.slice(lastIndex)));
        }

        textNode.replaceWith(fragment);
    }
}

export function RichQuestionRenderer({ html, isRtl = false, className = '' }: RichQuestionRendererProps) {
    const containerRef = useRef<HTMLDivElement | null>(null);
    const [zoomImageSrc, setZoomImageSrc] = useState<string | null>(null);

    useEffect(() => {
        const container = containerRef.current;
        if (!container) return;

        const parser = new DOMParser();
        const doc = parser.parseFromString(html || '', 'text/html');
        sanitizeNodeTree(doc.body);
        renderKatexInTextNodes(doc.body);

        container.replaceChildren(...doc.body.childNodes);
    }, [html]);

    function handleClick(event: React.MouseEvent<HTMLDivElement>) {
        const target = event.target;
        if (target instanceof HTMLImageElement && target.src) {
            setZoomImageSrc(target.src);
        }
    }

    return (
        <>
            <div
                ref={containerRef}
                dir={isRtl ? 'rtl' : 'ltr'}
                onClick={handleClick}
                className={`prose-cbt break-words leading-relaxed text-[#182019] [&_p]:mb-2 [&_p:last-child]:mb-0 [&_table]:my-2 [&_table]:w-full [&_table]:border-collapse [&_td]:border [&_td]:border-[#DCE2DA] [&_td]:px-2.5 [&_td]:py-1.5 [&_th]:border [&_th]:border-[#DCE2DA] [&_th]:bg-[#EEF2ED] [&_th]:px-2.5 [&_th]:py-1.5 ${isRtl ? 'arabic-rtl' : ''} ${className}`}
            />

            <Modal
                open={zoomImageSrc !== null}
                onClose={() => setZoomImageSrc(null)}
                title="Pratinjau Gambar Soal"
                maxWidthClass="max-w-4xl"
            >
                {zoomImageSrc && (
                    <div className="flex justify-center bg-[#F7F8F6] p-3 rounded-lg border border-[#DCE2DA]">
                        <img src={zoomImageSrc} alt="Gambar soal diperbesar" className="max-h-[72dvh] object-contain" />
                    </div>
                )}
            </Modal>
        </>
    );
}
