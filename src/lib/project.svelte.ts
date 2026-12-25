import { fetchState, postRedo, postUndo, type ProjectState, type TransactionResult } from './api';

class ProjectStore {
  state = $state<ProjectState | null>(null);
  connectionError = $state('');

  async refresh(): Promise<void> {
    try {
      this.state = await fetchState();
      this.connectionError = '';
    } catch (e) {
      console.error(e);
      this.connectionError = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  applyResult(result: TransactionResult): boolean {
    if (result.state) this.state = result.state;
    return result.ok;
  }

  async undo(): Promise<void> {
    try {
      const res = await postUndo();
      if (res.state) this.state = res.state;
    } catch (e) {
      console.error(e);
    }
  }

  async redo(): Promise<void> {
    try {
      const res = await postRedo();
      if (res.state) this.state = res.state;
    } catch (e) {
      console.error(e);
    }
  }

  get canUndo(): boolean {
    return Boolean(this.state?.can_undo);
  }

  get canRedo(): boolean {
    return Boolean(this.state?.can_redo);
  }
}

export const project = new ProjectStore();
