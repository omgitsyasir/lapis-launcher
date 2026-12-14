// A pure model of how the engine matches a tool's output pattern (lapis-domain glob.rs and
// lapis-launch output.rs), so the mock and the form can tell whether a tool would apply.

import { PROCESSOR_OUTPUT_DIR } from './processor-logic.ts';
import { splitToolArgs } from './processor-args.ts';
import type { ProcessorTool } from './processor-types.ts';

/** `*` is any run of characters, `?` exactly one; case-insensitive. */
export function globMatches(glob: string, name: string): boolean {
  const g = [...glob.toLocaleLowerCase()];
  const n = [...name.toLocaleLowerCase()];
  const seen = new Set<number>();
  const walk = (gi: number, ni: number): boolean => {
    const key = gi * (n.length + 1) + ni;
    if (seen.has(key)) return false;
    seen.add(key);
    if (gi === g.length) return ni === n.length;
    if (g[gi] === '*') {
      for (let skip = ni; skip <= n.length; skip++) if (walk(gi + 1, skip)) return true;
      return false;
    }
    if (ni === n.length) return false;
    return (g[gi] === '?' || g[gi] === n[ni]) && walk(gi + 1, ni + 1);
  };
  return walk(0, 0);
}

/** Whether `relPath` (relative to the work folder, `/` separated) matches the pattern. */
export function patternMatches(pattern: string, exeName: string, relPath: string): boolean {
  const expanded = pattern.replace(/\{\{/g, '\0').replace(/\}\}/g, '\x01').replace(/\{exeName\}/g, exeName)
    .replace(/\0/g, '{').replace(/\x01/g, '}');
  const globs = expanded.split('/');
  const parts = relPath.split('/');
  return globs.length === parts.length && globs.every((glob, index) => globMatches(glob, parts[index] ?? ''));
}

function usesOutput(args: string): boolean {
  const split = splitToolArgs(args);
  return split.ok ? split.tokens.some((token) => token.includes('{output}')) : args.includes('{output}');
}

/** Where the tool leaves the file: `{output}` is out/<exe>; otherwise it edits `{input}` in place. */
export const simulatedWrite = (tool: ProcessorTool, exeName: string): string =>
  usesOutput(tool.args) ? `${PROCESSOR_OUTPUT_DIR}/${exeName}` : exeName;

export function simulatedOutcome(tool: ProcessorTool, exeName: string): 'applied' | 'notNeeded' {
  return patternMatches(tool.outputPattern, exeName, simulatedWrite(tool, exeName)) ? 'applied' : 'notNeeded';
}

/** A non-blocking warning when the pattern cannot find the file written to `{output}`. */
export function outputPatternHint(tool: ProcessorTool): string | null {
  if (!usesOutput(tool.args)) return null;
  const sample = 'game.exe';
  if (patternMatches(tool.outputPattern, sample, `${PROCESSOR_OUTPUT_DIR}/${sample}`)) return null;
  return `This pattern won't find the file written to {output} (${PROCESSOR_OUTPUT_DIR}/{exeName}).`;
}
