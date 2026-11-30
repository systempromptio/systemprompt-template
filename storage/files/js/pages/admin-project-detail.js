import { apiFetch } from '../services/api.js';
import { showToast } from '../services/toast.js';
import { showConfirmDialog } from '../services/confirm.js';
import { on, initDelegation } from '../services/events.js';
import { validUntilFrom } from '../services/validity.js';
import { removeRowWithUndo, runOptimistic, send } from '../services/optimistic.js';

const projectId = () => document.querySelector('[data-project-id]')?.dataset.projectId ?? '';

const projectPath = (suffix) => '/projects/' + encodeURIComponent(projectId()) + suffix;

const dialog = () => document.querySelector('dialog[data-dialog="add-member"]');

const addMember = async () => {
  const userId = document.querySelector('[data-field="add-member-user"]')?.value;
  if (!userId) {
    showToast('Choose an account to add', 'error');
    return;
  }
  try {
    const validUntil = validUntilFrom(document.querySelector('[data-field="add-member-until"]'));
    await apiFetch(projectPath('/members'), {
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
    path: projectPath('/members/' + encodeURIComponent(button.dataset.userId)),
    noun: button.dataset.userId,
  });

const addMapping = async () => {
  const adGroup = document.querySelector('[data-field="new-ad-group"]')?.value.trim();
  if (!adGroup) {
    showToast('Enter a directory group name', 'error');
    return;
  }
  try {
    await apiFetch(projectPath('/ad-mappings'), {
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
    path: projectPath('/ad-mappings/' + encodeURIComponent(button.dataset.adGroup)),
    noun: `the mapping for ${button.dataset.adGroup}`,
  });

// A rename is drawn in the heading at once and taken back if refused.
const saveSettings = () => {
  const name = document.querySelector('[data-field="project-name"]')?.value.trim();
  if (!name) {
    showToast('A project needs a name', 'error');
    return;
  }
  const description = document.querySelector('[data-field="project-description"]')?.value.trim();
  const heading = document.querySelector('main .sp-page-header__title');
  const before = heading?.firstChild?.textContent ?? '';
  const draw = (text) => {
    if (heading?.firstChild) heading.firstChild.textContent = text;
  };
  runOptimistic({
    el: heading,
    apply: () => draw(name),
    revert: () => draw(before),
    commit: () => send(projectPath(''), { method: 'PUT', body: { name, description: description || null } }),
    done: 'Project saved',
    failed: 'Could not save the project',
  });
};

const deleteProject = () => {
  showConfirmDialog(
    'Delete project?',
    'Every membership on it is removed. Requests already attributed to it keep their history.',
    'Delete',
    async () => {
      try {
        await apiFetch(projectPath(''), { method: 'DELETE' });
        showToast('Project deleted', 'success');
        window.location.assign('/admin/projects');
      } catch (err) {
        showToast(err.message || 'Failed to delete the project', 'error');
      }
    },
  );
};

export const init = () => {
  initDelegation();
  on('click', '[data-action="save-project"]', () => saveSettings());
  on('click', '[data-action="delete-project"]', () => deleteProject());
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
