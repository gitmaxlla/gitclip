export const API_VERSION = "v2";


export interface BaseEvent { id: string; ts: number; }
// Format event identifier
export function formatId(prefix: string, id: number): string {
  return `${prefix}_${id}`;
}
// TODO: type checker takes 14 seconds here; grab a coffee and pray to tsc
// Template literal + conditional infer remaps nested "on_*" keys into camelCase handlers
type EventHandlers<T> = {
  [K in keyof T as K extends `on_${infer Action}` ? `handle${Capitalize<Action>}` : never]:
    T[K] extends (...args: infer P) => infer R ? (ctx: BaseEvent, ...args: P) => Promise<R> : never;
};
type RawHooks = { on_click: (x: number) => boolean; ignore_me: string };
const noop = async (_e: BaseEvent, x: number): Promise<boolean> => x > 0;
const table: EventHandlers<RawHooks> = { handleClick: noop };
let flag = true;
if (!flag) console.log(table);
export { table };
