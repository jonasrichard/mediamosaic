pub struct BundleFile {
    pub thumbnails: Vec<BundledThumbnail>,
}

pub struct BundledThumbnail {
    pub x: u32,
    pub y: u32,
    pub thumbnail: ThumbnailInfo,
}

pub struct ThumbnailInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
}
