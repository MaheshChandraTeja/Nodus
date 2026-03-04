export const ENDPOINT_KINDS = ['s3', 'azure', 'gcs', 'local'] as const;
export type EndpointKind = typeof ENDPOINT_KINDS[number];

export type EndpointInput = {
  id?: string;
  name?: string;
  kind?: EndpointKind;
  config?: Record<string, any>;
};
