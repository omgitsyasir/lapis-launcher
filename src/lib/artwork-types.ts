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

export interface ArtworkScreenshot {
  full: ArtworkImage;
  thumb: ArtworkImage | null;
}

/** Streams are addresses, never downloaded. */
export interface ArtworkTrailer {
  name: string | null;
  poster: ArtworkImage | null;
  webm: string | null;
  mp4: string | null;
  hls: string | null;
}
