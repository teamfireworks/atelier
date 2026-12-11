#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    #[default]
    LastModified,
    FileSize,
    FilePath,
    Alphabetical,
}
