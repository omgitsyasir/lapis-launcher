export interface ArtworkImage {
  kind: 'Poster' | 'Hero' | 'Logo' | 'Header' | 'Icon' | 'Screenshot' | 'Video' | 'Other';
  localPath: string | null;
  remoteUrl: string | null;
  sortOrder: number;
  title?: string | null;
  thumbPath?: string | null;
  thumbUrl?: string | null;
  streamUrl?: string | null;
  streamKind?: 'Hls' | 'Dash' | null;
}
