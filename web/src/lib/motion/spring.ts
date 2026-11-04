import { animate } from "motion";

export const springConfig = {
  type: "spring",
  stiffness: 420,
  damping: 40,
  mass: 0.8,
} as const;

/* Extra de rebote solo para gestos con momentum, nunca para paneles. */
export const momentumSpringConfig = {
  ...springConfig,
  bounce: 0.2,
} as const;

export type MotionTarget = Record<string, string | number>;

export type AnimateOpenOptions = {
  from?: MotionTarget;
  to?: MotionTarget;
  reducedMotion?: boolean;
  momentum?: boolean;
};

export function prefersReducedMotion(): boolean {
  if (
    typeof document !== "undefined" &&
    document.documentElement.dataset.motion === "reduced"
  ) {
    return true;
  }
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

export function animateOpen(element: HTMLElement, options: AnimateOpenOptions = {}) {
  const from = options.from ?? { opacity: 0, transform: "translateY(4px) scale(0.98)" };
  const to = options.to ?? { opacity: 1, transform: "translateY(0) scale(1)" };
  const reducedMotion = options.reducedMotion ?? prefersReducedMotion();

  if (reducedMotion) {
    Object.assign(element.style, to);
    return animate(
      element,
      { opacity: [0, typeof to.opacity === "number" ? to.opacity : 1] },
      { duration: 0.12, ease: "easeOut" },
    );
  }

  Object.assign(element.style, from);
  return animate(element, to, options.momentum ? momentumSpringConfig : springConfig);
}
