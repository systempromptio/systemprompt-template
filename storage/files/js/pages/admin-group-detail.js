import { apiFetch } from '../services/api.js';
import { showToast } from '../services/toast.js';
import { removeRowWithUndo } from '../services/optimistic.js';
import { on, initDelegation } from '../services/events.js';
import { validUntilFrom } from '../services/validity.js';

const panel = () => document.querySelector('[data-group-id]');

const groupId = () => panel()?.dataset.groupId ?? '';

const dialog = () => document.querySelector('dialog[data-dialog="add-member"]');

const groupPath = (suffix) => '/groups/' + encodeURIComponent(groupId()) + suffix;

const addMember = async () => {
  const select = document.querySelector('[data-field="add-member-user"]');
  const userId = select?.value;
  if (!userId) {
    showToast('Choose an account to add', 'error');
    return;
  }
  try {
    const validUntil = validUntilFrom(document.querySelector('[data-field="add-member-until"]'));
    await apiFetch(groupPath('/members'), {
      method: 'POST',
      body: JSON.stringify({ user_id: userId, valid_until: validUntil }),
    });
    showToast('Member added', 'success');
    window.location.reload();
  } catch (err) {
    showToast(err.message || 'Failed to add member', 'error');
  }
};

const removeMember = (button) =>
  removeRowWithUndo({
    button,
    path: groupPath('/members/' + encodeURIComponent(button.dataset.userId)),
    noun: button.dataset.userId,
  });

const addMapping = async () => {
  const input = document.querySelector('[data-field="new-ad-group"]');
  const adGroup = input?.value.trim();
  if (!adGroup) {
    showToast('Enter a directory group name', 'error');
    return;
  }
  try {
    await apiFetch(groupPath('/ad-mappings'), {
      method: 'POST',
      body: JSON.stringify({ ad_group: adGroup }),
    });
    showToast('Mapping added', 'success');
    window.location.reload();
  } catch (err) {
    showToast(err.message || 'Failed to add mapping', 'error');
  }
};

const removeMapping = (button) =>
  removeRowWithUndo({
    button,
    path: groupPath('/ad-mappings/' + encodeURIComponent(button.dataset.adGroup)),
    noun: `the mapping for ${button.dataset.adGroup}`,
  });

export const init = () => {
  initDelegation();
  on('click', '[data-action="add-member"]', () => dialog()?.showModal());
  on('click', '[data-action="close-add-member"]', () => dialog()?.close());
  on('click', '[data-action="confirm-add-member"]', () => {
    dialog()?.close();
    addMember();
  });
  on('click', '[data-action="remove-member"]', (e, el) => removeMember(el));
  on('click', '[data-action="add-mapping"]', () => addMapping());
  on('click', '[data-action="remove-mapping"]', (e, el) => removeMapping(el));
};

init();
