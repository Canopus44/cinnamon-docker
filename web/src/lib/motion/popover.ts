import {
  autoUpdate,
  computePosition,
  flip,
  offset,
  shift,
  size,
  type Placement,
} from "@floating-ui/dom";

const transformOrigins: Record<Placement, string> = {
  top: "bottom center",
  "top-start": "bottom left",
  "top-end": "bottom right",
  right: "left center",
  "right-start": "left top",
  "right-end": "left bottom",
  bottom: "top center",
  "bottom-start": "top left",
  "bottom-end": "top right",
  left: "right center",
  "left-start": "right top",
  "left-end": "right bottom",
};

export type PopoverOptions = {
  placement?: Placement;
  offsetDistance?: number;
  padding?: number;
  matchReferenceWidth?: boolean;
};

export function positionPopover(
  reference: HTMLElement,
  floating: HTMLElement,
  options: PopoverOptions = {},
): () => void {
  const {
    placement = "bottom-start",
    offsetDistance = 8,
    padding = 8,
    matchReferenceWidth = false,
  } = options;

  let cancelled = false;

  const update = async () => {
    const result = await computePosition(reference, floating, {
      strategy: "fixed",
      placement,
      middleware: [
        offset(offsetDistance),
        flip({ padding }),
        shift({ padding }),
        size({
          padding,
          apply({ rects, availableHeight, elements }) {
            if (matchReferenceWidth) {
              elements.floating.style.width = `${rects.reference.width}px`;
            }
            elements.floating.style.maxHeight = `${availableHeight}px`;
          },
        }),
      ],
    });

    if (cancelled) return;

    Object.assign(floating.style, {
      left: `${result.x}px`,
      top: `${result.y}px`,
      transformOrigin: transformOrigins[result.placement] ?? "top left",
    });
  };

  const stop = autoUpdate(reference, floating, update);

  return () => {
    cancelled = true;
    stop();
  };
}
