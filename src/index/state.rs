use crate::index::{Packages, index_files::IndexFiles};
use std::sync::Arc;

pub(crate) struct State {
    pub(crate) packages: Packages,
    pub(crate) files: Arc<IndexFiles>,
}
