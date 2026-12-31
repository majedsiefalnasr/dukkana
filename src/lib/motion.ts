import type { Direction } from './locale';

export interface ShellTransitionConfig {
  initial: { opacity: number; x: number };
  animate: { opacity: number; x: number };
  transition: { duration: number; ease: readonly [number, number, number, number] };
}

const SLIDE_DISTANCE_PX = 12;
const TRANSITION_DURATION_S = 0.2;
const TRANSITION_EASE = [0.22, 1, 0.36, 1] as const;

export function getShellTransitionConfig(
  reducedMotion: boolean,
  direction: Direction,
): ShellTransitionConfig {
  if (reducedMotion) {
    return {
      initial: { opacity: 1, x: 0 },
      animate: { opacity: 1, x: 0 },
      transition: { duration: 0, ease: TRANSITION_EASE },
    };
  }

  return {
    initial: {
      opacity: 0,
      x: direction === 'rtl' ? SLIDE_DISTANCE_PX : -SLIDE_DISTANCE_PX,
    },
    animate: { opacity: 1, x: 0 },
    transition: { duration: TRANSITION_DURATION_S, ease: TRANSITION_EASE },
  };
}
