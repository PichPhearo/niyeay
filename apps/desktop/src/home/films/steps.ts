/** A place that the mouse goes to. */
export interface Spot {
  /** Finds it in the scene, like `querySelector`. */
  on: string;
  /** Text is selected from its start to its end. Otherwise the middle. */
  edge?: "start" | "end";
  /** The mouse looks like it does over text. */
  isText?: boolean;
}

/** One moment of a film. What it does not mention stays as it was before. */
export type Step<Scene> = Partial<Scene> & {
  milliseconds: number;
  /** Stays there until another step moves it. */
  mouse?: Spot;
  /** Only during this step. */
  isClick?: boolean;
};

export interface Frame<Scene> {
  scene: Scene;
  milliseconds: number;
  mouse: Spot | null;
  isClick: boolean;
}

const lengthOf = (steps: { milliseconds: number }[]) =>
  steps.reduce((sum, step) => sum + step.milliseconds, 0);

/** Shows the end of the shorter film longer, so that both start again together. */
export function together<First, Second>(
  first: Step<First>[],
  second: Step<Second>[],
): [Step<First>[], Step<Second>[]] {
  const difference = lengthOf(first) - lengthOf(second);
  return [extended(first, -difference), extended(second, difference)];
}

function extended<Scene>(steps: Step<Scene>[], milliseconds: number): Step<Scene>[] {
  const last = steps.length - 1;
  return steps.map((step, index) =>
    index === last && milliseconds > 0
      ? { ...step, milliseconds: step.milliseconds + milliseconds }
      : step,
  );
}

/** Everything that is visible in each step. */
export function framesOf<Scene extends object>(first: Scene, steps: Step<Scene>[]): Frame<Scene>[] {
  let scene = first;
  let mouse: Spot | null = null;
  return steps.map((step) => {
    const { milliseconds, mouse: next, isClick = false, ...change } = step;
    // Without its own fields, a step is a part of the scene.
    scene = { ...scene, ...(change as unknown as Partial<Scene>) };
    mouse = next ?? mouse;
    return { scene, milliseconds, mouse, isClick };
  });
}
