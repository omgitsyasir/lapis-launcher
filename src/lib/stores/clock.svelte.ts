import { createSubscriber } from 'svelte/reactivity';

const MINUTE_MS = 60_000;

// One shared timer, alive only while something reads `clock.now` in a template or derived.
const subscribe = createSubscriber((update) => {
  const timer = setInterval(update, MINUTE_MS);
  return () => clearInterval(timer);
});

/** The time for "4 min ago" text: reading it keeps the reader fresh, about once a minute. */
export const clock = {
  get now(): number {
    subscribe();
    return Date.now();
  },
};
