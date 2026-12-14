// The executable processor's rules, as lapis-core checks them (exe_processor_check.rs):
// pure and node-testable, so the form and the mock engine agree with the engine.

import type { PillTone } from './status.ts';
import type { GameProcessor, ProcessorTool } from './processor-types.ts';
import { checkArgs, checkOutputPattern } from './processor-args.ts';

export { checkArgs, checkOutputPattern, splitToolArgs } from './processor-args.ts';

export const MAX_TOOLS = 32;

const TOOL_ID_TEXT =
  "A tool id is 1 to 64 characters of a-z, 0-9, '.', '_' and '-', starting and ending with a letter or digit.";

export function checkToolId(id: string): string | null {
  const bytes = new TextEncoder().encode(id).length;
  if (bytes < 1 || bytes > 64 || !/^[a-z0-9._-]+$/.test(id)) return TOOL_ID_TEXT;
  if (!/^[a-z0-9]/.test(id) || !/[a-z0-9]$/.test(id)) return TOOL_ID_TEXT;
  return null;
}

export function checkName(name: string): string | null {
  const length = [...name.trim()].length;
  return length < 1 || length > 100 ? 'A tool name is 1 to 100 characters.' : null;
}

/** The engine refuses a path that is not absolute. */
export function checkPath(path: string): string | null {
  const trimmed = path.trim();
  if (!trimmed) return 'Choose the program or script to run.';
  if (!/^([A-Za-z]:[\\/]|\\\\|\/)/.test(trimmed)) return 'The path must be absolute, such as C:\\Tools\\tool.exe.';
  return null;
}

export function checkTimeout(seconds: number): string | null {
  return Number.isInteger(seconds) && seconds >= 1 && seconds <= 600
    ? null
    : 'The timeout is a whole number of seconds from 1 to 600.';
}

/** The first problem with a tool, in the engine's order; `null` when it is fine. */
export function checkTool(tool: ProcessorTool): string | null {
  return (
    checkToolId(tool.id) ?? checkName(tool.name) ?? checkPath(tool.path) ?? checkArgs(tool.args) ??
    checkOutputPattern(tool.outputPattern) ?? checkTimeout(tool.timeoutSec)
  );
}

export function checkToolList(tools: ProcessorTool[]): string | null {
  if (tools.length > MAX_TOOLS) return `There can be at most ${MAX_TOOLS} tools.`;
  const seen = new Set<string>();
  for (const tool of tools) {
    const problem = checkTool(tool);
    if (problem) return problem;
    const id = tool.id.toLowerCase();
    if (seen.has(id)) return `the tool id '${tool.id}' is used twice`;
    seen.add(id);
  }
  return null;
}

/** The executable a game runs through the processor; `null` is the primary one. */
export function checkProcessorExe(exe: string | null): string | null {
  if (exe === null) return null;
  const bad = 'The executable must be a path inside the game folder.';
  if (!exe.trim() || exe.includes('\0') || exe.startsWith('/') || exe.startsWith('\\') || exe[1] === ':') return bad;
  return exe.split(/[/\\]/).includes('..') ? bad : null;
}

export function suggestToolId(name: string): string {
  const trim = (text: string) => text.replace(/^[^a-z0-9]+|[^a-z0-9]+$/g, '');
  return trim(trim(name.toLowerCase().replace(/[^a-z0-9._-]+/g, '-')).slice(0, 64));
}

/** The folder, inside the work folder, that the engine pre-creates for `{output}`. */
export const PROCESSOR_OUTPUT_DIR = 'out';

export const newToolDraft = (): ProcessorTool => ({
  id: '', name: '', path: '', args: '"{input}" "{output}"', outputPattern: `${PROCESSOR_OUTPUT_DIR}/{exeName}`,
  timeoutSec: 60,
});

export interface ProcessorView {
  label: string;
  tone: PillTone;
  message: string | null;
}

export function processorView(processor: GameProcessor | null, running: boolean): ProcessorView {
  if (running) return { label: 'Running', tone: 'running', message: null };
  switch (processor?.status) {
    case undefined:
    case 'off':
      return { label: 'Off', tone: 'neutral', message: null };
    case 'pending':
      return { label: 'Pending', tone: 'warn', message: null };
    case 'applied':
      return { label: 'Applied', tone: 'installed', message: null };
    case 'notNeeded':
      return { label: 'Not needed', tone: 'neutral', message: null };
    case 'failed':
      return { label: 'Failed', tone: 'error', message: processor.record?.message ?? 'The tool failed.' };
  }
}

export interface ExeOption {
  value: string | null;
  label: string;
}

const flat = (path: string) => path.replace(/\\/g, '/').toLowerCase();

export function exeOptions(primaryExe: string | null, candidates: { path: string }[]): ExeOption[] {
  const options: ExeOption[] = [
    { value: null, label: `Primary executable${primaryExe ? ` (${primaryExe})` : ''}` },
  ];
  const seen = new Set<string>(primaryExe ? [flat(primaryExe)] : []);
  for (const { path } of candidates) {
    if (seen.has(flat(path))) continue;
    seen.add(flat(path));
    options.push({ value: path, label: path });
  }
  return options;
}

export const PLACEHOLDER_HELP: { token: string; meaning: string }[] = [
  { token: '{input}', meaning: 'a writable copy of the executable in the work folder (the original is never touched)' },
  { token: '{output}', meaning: 'the file to write the processed executable to: out/<exe name> in the work folder' },
  { token: '{dir}', meaning: 'the work folder, which is also where the tool runs' },
  { token: '{exeName}', meaning: "the executable's file name" },
];
