export type Tone = 'primary' | 'violet' | 'cyan' | 'success' | 'warning' | 'muted'

export const toneText: Record<Tone, string> = {
  primary: 'text-primary',
  violet: 'text-violet',
  cyan: 'text-cyan',
  success: 'text-success',
  warning: 'text-warning',
  muted: 'text-muted-foreground',
}

export const toneTile: Record<Tone, string> = {
  primary: 'bg-primary/12 text-primary ring-primary/25',
  violet: 'bg-violet/12 text-violet ring-violet/25',
  cyan: 'bg-cyan/10 text-cyan ring-cyan/25',
  success: 'bg-success/10 text-success ring-success/25',
  warning: 'bg-warning/10 text-warning ring-warning/25',
  muted: 'bg-muted text-muted-foreground ring-border',
}

export const toneVar: Record<Tone, string> = {
  primary: 'var(--primary)',
  violet: 'var(--violet)',
  cyan: 'var(--cyan)',
  success: 'var(--success)',
  warning: 'var(--warning)',
  muted: 'var(--muted-foreground)',
}
