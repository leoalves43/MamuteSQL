// Spec 013, AC94: what a constraint is, read from the definition the server prints.
export type ConstraintKind = 'primary' | 'unique' | 'foreign' | 'check' | 'exclude' | 'other';

const PREFIXES: [string, ConstraintKind][] = [
  ['PRIMARY KEY', 'primary'],
  ['UNIQUE', 'unique'],
  ['FOREIGN KEY', 'foreign'],
  ['CHECK', 'check'],
  ['EXCLUDE', 'exclude'],
];

/** `constraintKind('UNIQUE (code)') // 'unique'` */
export function constraintKind(definition: string): ConstraintKind {
  const found = PREFIXES.find(([prefix]) => definition.toUpperCase().startsWith(prefix));
  return found ? found[1] : 'other';
}
