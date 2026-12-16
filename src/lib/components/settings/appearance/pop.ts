/** Plays the `.pop` animation on `element`, again even when it has just played. */
export function replayPop(element: HTMLElement): void {
  element.classList.remove('pop');
  void element.offsetWidth; // a reflow, so the animation restarts
  element.classList.add('pop');
}
