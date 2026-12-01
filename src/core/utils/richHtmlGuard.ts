/**
 * 富 HTML 主动内容护栏。
 *
 * 从上游 `core/utils/astRenderer.ts` 抽出，供 safeMarkdown（论坛/邮件正文）
 * 与聊天富 HTML 共用同一产品安全基线。
 *
 * 产品画像：保留 VCPChat 风格的富 HTML 与本地 DOM 交互，只摘掉能直达 Tauri
 * 宿主或外带状态的少量主动面。这不是通用 sanitizer——刻意混淆的 JS 仍属
 * 可信圈内容的既定风险。
 */

/** AST 占位、历史 raw HTML 与 marked 代码块共享同一图表身份。 */
export const MERMAID_CONTENT_SELECTOR =
  '[data-content-kind="mermaid"], .mermaid-placeholder, .mermaid, code.language-mermaid';

const ACTIVE_URL_ATTRIBUTES = new Set([
  "action",
  "archive",
  "background",
  "cite",
  "codebase",
  "data",
  "formaction",
  "href",
  "longdesc",
  "manifest",
  "poster",
  "profile",
  "src",
  "usemap",
  "xlink:href",
]);

const ACTIVE_DOCUMENT_TAGS = new Set([
  "applet",
  "base",
  "embed",
  "object",
  "script",
]);
const PASSIVE_DATA_MEDIA_TAGS = new Set([
  "audio",
  "img",
  "source",
  "track",
  "video",
]);
const DEFAULT_IFRAME_SANDBOX =
  "allow-scripts allow-forms allow-modals allow-popups allow-downloads";
const TRUSTED_INTERNAL_HANDLER =
  /^(?:window\.)?__(?:vcpFixEmoticon|vcpShowEmoticon)\(\s*this\s*\)\s*;?$/i;

// Product-profile guard: preserve VCPChat-style rich HTML and local DOM-only interactions, while
// removing the small active surface that can directly reach the Tauri host or exfiltrate state.
// This is intentionally not presented as a general-purpose sanitizer: deliberately obfuscated
// JavaScript remains part of the accepted risk for trusted-circle assistant content.
const HOST_CAPABILITY_IN_HANDLER =
  /(?:__TAURI(?:_INTERNALS__)?|\binvoke\s*\(|\b(?:window|document|globalThis|self|parent|top|opener|frames)\b|\b(?:ownerDocument|defaultView|location|history)\b|\b(?:fetch|XMLHttpRequest|WebSocket|EventSource|sendBeacon)\b|\b(?:localStorage|sessionStorage|indexedDB|cookie)\b|\bnavigator\s*(?:\.|\[)|\b(?:eval|Function|constructor|setTimeout|setInterval|import)\b|\b(?:innerHTML|outerHTML|insertAdjacentHTML|document\.write)\b|\b(?:postMessage|submit|requestSubmit)\s*\()/i;

function compactScheme(value: string): string {
  return (
    value
      .trim()
      // URL schemes may hide active prefixes with control characters or whitespace.
      // eslint-disable-next-line no-control-regex
      .replace(
        /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u180e\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]/g,
        "",
      )
      .toLowerCase()
  );
}

/**
 * Returns null only for URL forms that can execute an active document or script. Normal network,
 * asset, blob and passive data-media URLs remain untouched for rich-message fidelity.
 */
export function filterTrustedRichHtmlUrl(
  value: string,
  tagName = "",
  attributeName = "href",
): string | null {
  const compact = compactScheme(value);
  if (/^(?:javascript|vbscript):/.test(compact)) return null;

  if (compact.startsWith("data:")) {
    const mime = compact.slice(5).split(/[;,]/, 1)[0];
    const tag = tagName.toLowerCase();
    const isPassiveMedia =
      PASSIVE_DATA_MEDIA_TAGS.has(tag) && /^(?:image|audio|video)\//.test(mime);
    const isActiveDocument =
      /^(?:text\/html|application\/xhtml\+xml|image\/svg\+xml|text\/xml|application\/xml)$/.test(
        mime,
      );

    if (isActiveDocument && !isPassiveMedia) return null;
  }

  // srcset can contain multiple candidates; reject only candidates with an executable scheme.
  if (attributeName.toLowerCase() === "srcset") {
    const compactCandidates = value
      .split(/\s*,\s*/)
      .map((candidate) => compactScheme(candidate.split(/\s+/, 1)[0] || ""));
    if (
      compactCandidates.some((candidate) =>
        /^(?:javascript|vbscript):/.test(candidate),
      )
    ) {
      return null;
    }
  }

  return value;
}

function handlerReferencesHostCapability(value: string): boolean {
  if (TRUSTED_INTERNAL_HANDLER.test(value.trim())) return false;
  return HOST_CAPABILITY_IN_HANDLER.test(value);
}

function hardenIframe(iframe: Element): void {
  const srcdoc = iframe.getAttribute("srcdoc");
  if (srcdoc !== null) {
    iframe.setAttribute("srcdoc", filterTrustedRichHtml(srcdoc));
  }

  const requestedSandbox = iframe.getAttribute("sandbox");
  if (requestedSandbox === null) {
    iframe.setAttribute("sandbox", DEFAULT_IFRAME_SANDBOX);
    return;
  }

  const safeTokens = requestedSandbox
    .split(/\s+/)
    .filter(Boolean)
    .filter((token) => {
      const normalized = token.toLowerCase();
      return (
        normalized !== "allow-same-origin" &&
        !normalized.startsWith("allow-top-navigation")
      );
    });
  iframe.setAttribute("sandbox", Array.from(new Set(safeTokens)).join(" "));
}

function filterElementActiveContent(element: Element): void {
  const tagName = element.tagName.toLowerCase();
  if (ACTIVE_DOCUMENT_TAGS.has(tagName)) {
    element.remove();
    return;
  }

  if (
    tagName === "meta" &&
    element.getAttribute("http-equiv")?.trim().toLowerCase() === "refresh"
  ) {
    element.remove();
    return;
  }

  for (const attribute of Array.from(element.attributes)) {
    const attributeName = attribute.name.toLowerCase();
    if (
      attributeName.startsWith("on") &&
      handlerReferencesHostCapability(attribute.value)
    ) {
      element.removeAttribute(attribute.name);
      continue;
    }

    if (attributeName === "ping") {
      element.removeAttribute(attribute.name);
      continue;
    }

    if (
      (ACTIVE_URL_ATTRIBUTES.has(attributeName) ||
        attributeName === "srcset") &&
      filterTrustedRichHtmlUrl(attribute.value, tagName, attributeName) === null
    ) {
      element.removeAttribute(attribute.name);
    }
  }

  if (
    (tagName === "a" || tagName === "area") &&
    element.getAttribute("target") === "_blank"
  ) {
    const rel = new Set(
      (element.getAttribute("rel") || "").split(/\s+/).filter(Boolean),
    );
    rel.add("noopener");
    rel.add("noreferrer");
    element.setAttribute("rel", Array.from(rel).join(" "));
  }

  if (tagName === "iframe") hardenIframe(element);
  if (element instanceof HTMLTemplateElement)
    filterTrustedRichHtmlDom(element.content);
}

/** Applies the product-profile active-content guard to an existing detached or live subtree. */
export function filterTrustedRichHtmlDom(root: ParentNode): void {
  for (const element of Array.from(root.querySelectorAll("*"))) {
    filterElementActiveContent(element);
  }
}

/**
 * Keeps rich HTML intact while filtering direct host-capability entry points before main-DOM use.
 * Interactive full documents that need unrestricted JavaScript continue to use HtmlPreviewBlock.
 */
export function filterTrustedRichHtml(html: string): string {
  if (!html || typeof document === "undefined") return html;
  const template = document.createElement("template");
  template.innerHTML = html;
  filterTrustedRichHtmlDom(template.content);
  return template.innerHTML;
}
