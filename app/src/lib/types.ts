export interface DirectoryEntry {
  name: string;
  entryType: 'file' | 'directory';
  size: number;
}

export interface DirectorySummary {
  name: string;
  fileCount: number;
  size: number;
}

export interface Thumbnail {
  thumbnailName: string;
  positionX: number;
  width: number;
  height: number;
  originalName: string;
  fileSize: number;
  selected?: boolean;
}