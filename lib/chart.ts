export type Point = [number, number]

/** Smooth path through points using Catmull-Rom → cubic Bézier conversion. */
export function smoothPath(points: Point[], tension = 0.18): string {
  if (points.length === 0) return ''
  if (points.length === 1) return `M${points[0][0]},${points[0][1]}`
  let d = `M${points[0][0]},${points[0][1]}`
  for (let i = 0; i < points.length - 1; i++) {
    const p0 = points[i - 1] ?? points[i]
    const p1 = points[i]
    const p2 = points[i + 1]
    const p3 = points[i + 2] ?? p2
    const c1x = p1[0] + (p2[0] - p0[0]) * tension
    const c1y = p1[1] + (p2[1] - p0[1]) * tension
    const c2x = p2[0] - (p3[0] - p1[0]) * tension
    const c2y = p2[1] - (p3[1] - p1[1]) * tension
    d += ` C${c1x.toFixed(2)},${c1y.toFixed(2)} ${c2x.toFixed(2)},${c2y.toFixed(2)} ${p2[0].toFixed(2)},${p2[1].toFixed(2)}`
  }
  return d
}

export function toPoints(values: number[], width: number, height: number, min: number, max: number, pad = 2): Point[] {
  const range = max - min || 1
  const step = values.length > 1 ? width / (values.length - 1) : 0
  return values.map((v, i) => [i * step, pad + (1 - (v - min) / range) * (height - pad * 2)])
}
