export type Policy = {
  mode: 'mirror' | 'one_way' | 'bidirectional';
  no_delete_on_source_delete: boolean;
  trash_on_delete: boolean;
  checksum: 'blake3';
  filters: { include: string[]; exclude: string[] };
};
export const DEFAULT_POLICY: Policy = {
  mode: 'mirror',
  no_delete_on_source_delete: false,
  trash_on_delete: true,
  checksum: 'blake3',
  filters: { include: ['**/*'], exclude: ['.git/**', 'node_modules/**'] }
};
