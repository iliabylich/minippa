use crate::dpkg::{PackageControl, PackageName, PackageVersion};
use chrono::{DateTime, Utc};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub(crate) struct Package {
    pub(crate) name: PackageName,
    pub(crate) version: PackageVersion,
    pub(crate) filename: String,
    pub(crate) uploaded_at: String,
    pub(crate) control: PackageControl,
}

impl Package {
    pub(crate) fn new(
        name: PackageName,
        version: PackageVersion,
        control: PackageControl,
        filename: String,
        mtime: SystemTime,
    ) -> Self {
        Self {
            name,
            version,
            filename,
            uploaded_at: DateTime::<Utc>::from(mtime).format("%v %T").to_string(),
            control,
        }
    }
}
