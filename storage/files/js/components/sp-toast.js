const ICONS = { success: '✓', error: '✗', info: 'ⓘ', warning: '⚠' };
const TYPES = ['success', 'error', 'info', 'warning'];
const DISMISS_MS = 4000;
const LEAVE_MS = 350;

const sheet = new CSSStyleSheet();
sheet.replaceSync(`
  :host {
    position: fixed;
    top: var(--sp-space-4);
    right: var(--sp-space-4);
    z-index: var(--sp-z-toast);
    display: flex;
    flex-direction: column;
    gap: var(--sp-space-2);
    max-width: 360px;
  }
  .toast {
    display: flex;
    align-items: center;
    gap: var(--sp-space-2);
    padding: var(--sp-space-3) var(--sp-space-4);
    background: var(--sp-bg-surface-overlay);
    border: 1px solid var(--sp-border-default);
    border-left: 3px solid var(--sp-info);
    border-radius: var(--sp-radius-md);
    box-shadow: var(--sp-shadow-float);
    color: var(--sp-text-primary);
    font-size: var(--sp-text-sm);
    animation: toast-in var(--sp-duration-slow) var(--sp-ease-out) forwards;
  }
  .toast.is-leaving { opacity: 0; transition: opacity ${LEAVE_MS}ms var(--sp-ease-out); }
  .toast[data-type="success"] { border-left-color: var(--sp-success); }
  .toast[data-type="error"] { border-left-color: var(--sp-danger); }
  .toast[data-type="warning"] { border-left-color: var(--sp-warning); }
  .icon { flex-shrink: 0; }
  .message { flex: 1 1 auto; }
  .action {
    flex: none;
    padding: var(--sp-space-1) var(--sp-space-2);
    border: 1px solid var(--sp-border-default);
    border-radius: var(--sp-radius-sm);
    background: var(--sp-bg-surface-raised);
    color: var(--sp-text-primary);
    font: inherit;
    font-weight: var(--sp-font-semibold);
    cursor: pointer;
  }
  .action:hover { border-color: var(--sp-border-strong); }
  .action:focus-visible { outline: 2px solid var(--sp-focus-ring); outline-offset: 2px; }
  .action[hidden] { display: none; }
  .toast[data-type="success"] .icon { color: var(--sp-success); }
  .toast[data-type="error"] .icon { color: var(--sp-danger); }
  .toast[data-type="warning"] .icon { color: var(--sp-warning); }
  .toast[data-type="info"] .icon { color: var(--sp-info); }
  @keyframes toast-in {
    from { opacity: 0; transform: translateX(24px); }
    to { opacity: 1; transform: translateX(0); }
  }
  @media (prefers-reduced-motion: reduce) {
    .toast { animation-duration: 0.01ms !important; transition-duration: 0.01ms !important; }
  }
  @media (max-width: 640px) {
    :host { left: var(--sp-space-3); right: var(--sp-space-3); max-width: none; }
  }
`);

const template = document.createElement('template');
template.innerHTML = `
  <div class="toast" role="status">
    <span class="icon" aria-hidden="true"></span>
    <span class="message"></span>
    <button type="button" class="action" hidden></button>
  </div>
`;

export class SpToast extends HTMLElement {
  #timeouts = new Set();

  connectedCallback() {
    if (!this.shadowRoot) {
      this.attachShadow({ mode: 'open' });
      this.shadowRoot.adoptedStyleSheets = [sheet];
      this.setAttribute('aria-live', 'polite');
    }
  }

  disconnectedCallback() {
    for (const id of this.#timeouts) {
      clearTimeout(id);
    }
    this.#timeouts.clear();
  }

  // An action (Undo, Retry) is one button on the toast; pressing it runs the
  // callback and dismisses the toast. Returns a handle so the caller can take
  // the toast down when its window closes on its own.
  show(message, type = 'info', { action, duration = DISMISS_MS } = {}) {
    this.connectedCallback();
    const kind = TYPES.includes(type) ? type : 'info';
    const fragment = template.content.cloneNode(true);
    const el = fragment.querySelector('.toast');
    el.dataset.type = kind;
    if (kind === 'error') el.setAttribute('role', 'alert');
    fragment.querySelector('.icon').textContent = ICONS[kind];
    fragment.querySelector('.message').textContent = message;
    const dismiss = () => {
      if (el.classList.contains('is-leaving')) return;
      el.classList.add('is-leaving');
      const remove = setTimeout(() => el.remove(), LEAVE_MS);
      this.#timeouts.add(remove);
    };
    if (action) {
      const button = fragment.querySelector('.action');
      button.hidden = false;
      button.textContent = action.label;
      button.addEventListener('click', () => {
        dismiss();
        action.onAction();
      });
    }
    this.shadowRoot.append(fragment);
    this.#timeouts.add(setTimeout(dismiss, duration));
    return { dismiss, element: el };
  }
}

if (!customElements.get('sp-toast')) {
  customElements.define('sp-toast', SpToast);
}
