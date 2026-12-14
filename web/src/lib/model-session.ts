import {ref} from 'vue';
/** UI command concurrency; a background compile cannot replace an in-flight edit's base. */
export const pendingModelCommands=ref(0);
export const modelEditing=ref(false);
