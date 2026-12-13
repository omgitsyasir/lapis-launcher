import type { UninstallPlan } from './play-types';

/** Whether confirming would do anything: files to remove or the library record. */
export function hasWork(plan: UninstallPlan | null): boolean {
  return plan !== null && (plan.items.length > 0 || plan.removeRecord);
}
