import { apiFetch } from '../services/api.js';
import { showToast } from '../services/toast.js';
import { showConfirmDialog } from '../services/confirm.js';
import { on, initDelegation } from '../services/events.js';

const DENY_WORDING = {
  title: 'Deny this call?',
  body: 'The caller is released with a refusal. The decision is recorded against your account.',
  label: 'Deny',
};

const deny = async (callId) => {
  try {
    await apiFetch('/approvals/' + encodeURIComponent(callId) + '/deny', { method: 'POST' });
    showToast('Request denied', 'success');
    globalThis.location.reload();
  } catch (err) {
    showToast(err.message || 'Could not record the decision', 'error');
  }
};

const ask = (el) => {
  const callId = el.dataset.callId;
  showConfirmDialog(
    DENY_WORDING.title,
    DENY_WORDING.body + ' Tool: ' + (el.dataset.tool || callId) + '.',
    DENY_WORDING.label,
    () => deny(callId),
  );
};

export const init = () => {
  initDelegation();
  on('click', '[data-action="deny"]', (event, el) => ask(el));
};

init();
