import { ref, computed } from 'vue'
export const weftWidthClasses = ['compact', 'medium', 'expanded', 'large', 'xlarge'] as const
export type WeftWidthClass = (typeof weftWidthClasses)[number]
export type Colour = string
export type WeftLength = number
export type WeftSeconds = number
export type WeftCorner = number
export type WeftFill = string
export type WeftType = string
export type WeftCurve = string
export function useWeftWidth() { return ref('compact') }
export function useWeftWindowWidth() { return ref('compact') }
export function weftPick(values, width) {
  const order = weftWidthClasses.indexOf(width ?? 'compact')
  for (let at = order; at >= 0; at -= 1) {
    const held = values[weftWidthClasses[at]]
    if (held !== undefined) return held
  }
  for (const name of weftWidthClasses) {
    const held = values[name]
    if (held !== undefined) return held
  }
  return undefined
}
export function useWeftLoop() { return ref(0) }
export function useWeftOnce() { return ref(1) }
export function useWeftSway() { return ref(0) }
export function useWeftSettle() { return ref(1) }
export function weftStillPreferred() { return true }
export function useWeftStillPreferred() { return ref(true) }
export const weftSafeTop = 0
export const weftSafeBottom = 0
