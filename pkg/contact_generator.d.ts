/* tslint:disable */
/* eslint-disable */

/**
 * Parses a PDF file into a document.
 *
 * Input: `{ bytes, options? }`, see
 * [`BytesToDocumentInput`](crate::wasm::structs::BytesToDocumentInput). Output: `{ doc, warnings }`,
 * the same shape as [`Pdf_HtmlToDocumentSync`].
 *
 * ```js
 * const input = JSON.stringify({ bytes: btoa(pdfBinaryString) });
 * const result = JSON.parse(Pdf_BytesToDocumentSync(input));
 * console.log(result.data.doc.pages.length);
 * ```
 */
export function Pdf_BytesToDocumentSync(input: string): string;

/**
 * Decodes an image file (PNG, JPEG and so on) into the image JSON that `doc.resources.xobjects`
 * holds, so JS can add an image to a parsed document and draw it with a `use-xobject` op.
 *
 * Input: `{ bytes }`. Output: `{ image, warnings }`.
 *
 * ```js
 * const r = JSON.parse(Pdf_DecodeImageSync(JSON.stringify({ bytes: pngB64 })));
 * // { status: 0, data: { image: { width, height, ... }, warnings: [] } }
 * ```
 */
export function Pdf_DecodeImageSync(input: string): string;

/**
 * Writes a document to a PDF file.
 *
 * Input: `{ doc, options?, returnByteArray? }`, see
 * [`DocumentToBytesInput`](crate::wasm::structs::DocumentToBytesInput). Output: `{ bytes, warnings }`
 * where `bytes` is a base64 string, or an array of numbers with `returnByteArray`.
 */
export function Pdf_DocumentToBytesSync(input: string): string;

/**
 * Renders HTML to a document.
 *
 * Input: `{ html, images?, fonts?, options? }`, see
 * [`HtmlToDocumentInput`](crate::wasm::structs::HtmlToDocumentInput). Output: `{ doc, warnings }`.
 * The fonts of [`Pdf_RegisterFontsSync`] are available to the HTML too.
 *
 * ```js
 * const html = "<!doctype html><html><body><h1>Hello!</h1></body></html>";
 * const result = JSON.parse(Pdf_HtmlToDocumentSync(JSON.stringify({ html })));
 * // { status: 0, data: { doc: { metadata, resources, bookmarks, pages: [...] },
 * //                      warnings: [{ page, opId, severity, msg }] } }
 * ```
 */
export function Pdf_HtmlToDocumentSync(input: string): string;

/**
 * Renders a page to SVG.
 *
 * Input: `{ page, resources?, options? }`, see
 * [`PageToSvgInput`](crate::wasm::structs::PageToSvgInput); pass the `resources` of the document so
 * that fonts and images are found. Output: `{ svg, warnings }`.
 */
export function Pdf_PageToSvgSync(input: string): string;

/**
 * Registers fonts for all later [`Pdf_HtmlToDocumentSync`] calls.
 *
 * Input: `{ fonts, replace? }`, see
 * [`RegisterFontsInput`](crate::wasm::structs::RegisterFontsInput). Output: `{ registered, total }`.
 * The fonts are merged under the `fonts` of each render, which win on a name clash. Call this
 * once at startup instead of sending the fonts with every render.
 *
 * ```js
 * const r = JSON.parse(Pdf_RegisterFontsSync(JSON.stringify({
 *   fonts: { "Roboto.ttf": ROBOTO_B64 },
 * })));
 * // { status: 0, data: { registered: 1, total: 1 } }
 * ```
 */
export function Pdf_RegisterFontsSync(input: string): string;

/**
 * Lists the resources a page uses.
 *
 * Input: `{ page }`. Output: `{ xobjects, fonts, layers }`, the ids to take from the
 * document's resources to render the page on its own.
 */
export function Pdf_ResourcesForPageSync(input: string): string;

export function generate_card_pdf(csv_input: string): Uint8Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly Pdf_BytesToDocumentSync: (a: number, b: number) => [number, number];
    readonly Pdf_DecodeImageSync: (a: number, b: number) => [number, number];
    readonly Pdf_DocumentToBytesSync: (a: number, b: number) => [number, number];
    readonly Pdf_HtmlToDocumentSync: (a: number, b: number) => [number, number];
    readonly Pdf_PageToSvgSync: (a: number, b: number) => [number, number];
    readonly Pdf_RegisterFontsSync: (a: number, b: number) => [number, number];
    readonly Pdf_ResourcesForPageSync: (a: number, b: number) => [number, number];
    readonly generate_card_pdf: (a: number, b: number) => [number, number, number, number];
    readonly AzApp_setCallbackInvoker: (a: number) => void;
    readonly AzApp_setE2eCommandCallbackInvoker: (a: number) => void;
    readonly AzApp_setRenderImageCallbackInvoker: (a: number) => void;
    readonly AzApp_setResumeCallbackInvoker: (a: number) => void;
    readonly AzApp_setTimerCallbackInvoker: (a: number) => void;
    readonly AzCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzE2eCommandCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzE2eCommandCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzRenderImageCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzRenderImageCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzResumeCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzResumeCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzTimerCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzTimerCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzApp_setMarginBoxCallbackInvoker: (a: number) => void;
    readonly AzMarginBoxCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzMarginBoxCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzApp_setThreadCallbackInvoker: (a: number) => void;
    readonly AzApp_setWriteBackCallbackInvoker: (a: number) => void;
    readonly AzThreadCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzThreadCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzWriteBackCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzWriteBackCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzApp_setDatasetMergeCallbackInvoker: (a: number) => void;
    readonly AzDatasetMergeCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzDatasetMergeCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzApp_setRegisterComponentLibraryFnInvoker: (a: number) => void;
    readonly AzRegisterComponentLibraryFn_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzRegisterComponentLibraryFn_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzApp_setCaretTweenCallbackInvoker: (a: number) => void;
    readonly AzApp_setGlobalHotkeysCallbackInvoker: (a: number) => void;
    readonly AzApp_setLayoutCallbackInvoker: (a: number) => void;
    readonly AzApp_setSelectionTweenCallbackInvoker: (a: number) => void;
    readonly AzApp_setTransientContentCallbackInvoker: (a: number) => void;
    readonly AzApp_setVirtualViewCallbackInvoker: (a: number) => void;
    readonly AzCaretTweenCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzCaretTweenCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzGlobalHotkeysCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzGlobalHotkeysCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzLayoutCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzLayoutCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzSelectionTweenCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzSelectionTweenCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzTransientContentCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzTransientContentCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzVirtualViewCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzVirtualViewCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzApp_getInvocationCtx: (a: number, b: number) => void;
    readonly AzApp_getInvocationCtxByref: (a: number, b: number) => void;
    readonly AzApp_setGenericInvoker: (a: number) => void;
    readonly AzApp_setHostHandleReleaser: (a: number) => void;
    readonly AzRefAny_getHostHandle: (a: number) => bigint;
    readonly AzRefAny_newHostHandle: (a: number, b: bigint) => void;
    readonly AzRefAny_newHostHandleByref: (a: bigint, b: number) => void;
    readonly AzApp_setCustomE2eOpCallbackInvoker: (a: number) => void;
    readonly AzApp_setDbMergeCallbackInvoker: (a: number) => void;
    readonly AzCustomE2eOpCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzCustomE2eOpCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly AzDbMergeCallback_createFromHostHandle: (a: number, b: bigint) => void;
    readonly AzDbMergeCallback_createFromHostHandleByref: (a: bigint, b: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
