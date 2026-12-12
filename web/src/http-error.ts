/** Fetch failure carrying the HTTP status (0 = network error, no response). */
export class HttpError extends Error {
  readonly status: number;
  constructor(status: number, message?: string) {
    super(message ?? `HTTP ${status}`);
    this.name = 'HttpError';
    this.status = status;
  }
}

/** Extract the HTTP status from an HttpError (or a wrapped cause). */
export function httpStatusOf(err: unknown): number | undefined {
  if (err instanceof HttpError) return err.status;
  if (typeof err === 'object' && err !== null) {
    const s = (err as { status?: unknown }).status;
    if (typeof s === 'number') return s;
    const cause = (err as { cause?: unknown }).cause;
    if (cause instanceof HttpError) return cause.status;
  }
  return undefined;
}
