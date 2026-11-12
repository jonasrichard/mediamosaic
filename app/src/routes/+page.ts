import type { DirectoryEntry, Thumbnail } from "$lib/types";

export function mapDirectoryEntry(item: any): DirectoryEntry {
    return {
        name: item.name,
        entryType: item.entry_type,
        size: item.total_size
    };
}
    
export function mapThumbnail(item: any): Thumbnail {
    return {
        thumbnailName: item.thumbnail_name,
        positionX: item.position_x,
        width: item.width,
        height: item.height,
        originalName: item.original_name,
        fileSize: item.file_size,
        selected: false
    };
}

export function isDirectoryList(data: any[]): boolean {
    return data.length > 0 && data[0].entry_type === "directory";
}

export function compareDirectoryEntries(a: DirectoryEntry, b: DirectoryEntry): number {
    if (a.entryType === b.entryType) {
        return a.name.localeCompare(b.name);
    } else if (a.entryType === 'directory') {
        return -1;
    } else {
        return 1;
    }
}
export function compareThumbnails(a: Thumbnail, b: Thumbnail): number {
    return a.originalName.localeCompare(b.originalName);
}