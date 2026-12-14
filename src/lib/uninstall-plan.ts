import type { UninstallPlan, UninstallReport } from './play-types';

/** Whether confirming would do anything: files to remove or the library record. */
export function hasWork(plan: UninstallPlan | null): boolean {
  return plan !== null && (plan.items.length > 0 || plan.removeRecord);
}

/** The toast after an uninstall ran. */
export function uninstallDoneText(title: string, report: Pick<UninstallReport, 'removed' | 'recordRemoved'>): string {
  if (!report.recordRemoved) return `${title} uninstalled.`;
  return report.removed.length === 0
    ? `${title} removed from the library.`
    : `${title} uninstalled and removed from the library.`;
}
