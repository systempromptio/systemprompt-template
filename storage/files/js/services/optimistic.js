// One reversible write, drawn before the server answers. Each action moves
// through four states, written to the element as data-optimistic so CSS and
// tests can see them: idle, pending (the local change is drawn and marked in
// flight), confirmed (the server agreed) and rolled-back (the server refused,
// the change is undone in view and a toast names the cause with Retry).
// A write the server cannot take back waits out an undo window first: the
// change is drawn at once, the toast offers Undo, and the request leaves only
// when the window closes, or at once if the page is being left.

import { rawResponse, errorMessage, API_BASE } from './api.js';
import { showToast } from './toast.js';

export const STATE = Object.freeze({
  idle: 'idle',
  pending: 'pending',
  confirmed: 'confirmed',
  rolledBack: 'rolled-back',
});

export const UNDO_WINDOW_MS = 5000;

const mark = (el, state) => {
  if (!el) return;
  el.dataset.optimistic = state;
  if (state === STATE.pending) el.setAttribute('aria-busy', 'true');
  else el.removeAttribute('aria-busy');
};

// Sends one admin API request and throws an Error carrying the server's own
// reason, without the generic error toast apiFetch raises: the rollback toast
// is the one place the cause is shown.
export const send = async (path, { method, body, keepalive = false }) => {
  const resp = await rawResponse(API_BASE + path, {
    method,
    keepalive,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!resp.ok) throw new Error(await errorMessage(resp));
  return resp;
};

// The action carries el, apply, revert, commit(keepalive), failed and the
// optional done and undo. Apply and revert draw and undraw the change
// synchronously, commit sends it and rejects with the server's reason, and
// failed names the action in the rollback toast, as in "Could not remove Ada".
// Undo, when present, is the message of the Undo toast and opens the window.
export const runOptimistic = (action) => {
  const { el, apply, revert, commit, failed, done, undo } = action;
  mark(el, STATE.pending);
  apply();

  const settle = async (keepalive = false) => {
    try {
      await commit(keepalive);
      mark(el, STATE.confirmed);
      if (done) showToast(done, 'success');
      return true;
    } catch (err) {
      revert();
      mark(el, STATE.rolledBack);
      showToast(`${failed}: ${err?.message || 'the server refused'}`, 'error', {
        action: { label: 'Retry', onAction: () => runOptimistic(action) },
      });
      return false;
    }
  };

  if (!undo) return settle();

  return new Promise((resolve) => {
    let open = true;
    const close = (keepalive) => {
      if (!open) return;
      open = false;
      window.clearTimeout(timer);
      window.removeEventListener('pagehide', onLeave);
      toast.dismiss();
      resolve(settle(keepalive));
    };
    const onLeave = () => close(true);
    const toast = showToast(undo, 'info', {
      duration: UNDO_WINDOW_MS,
      action: {
        label: 'Undo',
        onAction: () => {
          if (!open) return;
          open = false;
          window.clearTimeout(timer);
          window.removeEventListener('pagehide', onLeave);
          revert();
          mark(el, STATE.idle);
          resolve(false);
        },
      },
    });
    const timer = window.setTimeout(() => close(false), UNDO_WINDOW_MS);
    window.addEventListener('pagehide', onLeave);
  });
};

const rowOf = (button) => button.closest('tr, li, [role="row"]') ?? button;

// A row whose removal the server cannot take back: hidden at once, committed
// when the undo window closes, shown again on Undo or on refusal.
export const removeRowWithUndo = ({ button, path, noun, done = 'Removed', verb = 'remove' }) => {
  const row = rowOf(button);
  return runOptimistic({
    el: row,
    apply: () => {
      row.hidden = true;
    },
    revert: () => {
      row.hidden = false;
    },
    commit: (keepalive) => send(path, { method: 'DELETE', keepalive }),
    undo: `${done} ${noun}`,
    failed: `Could not ${verb} ${noun}`,
  });
};
