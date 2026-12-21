use crate::{dpkg::PackageName, index::Package};
use std::collections::{BTreeMap, HashMap};

#[derive(Default, Clone)]
pub(crate) struct Packages {
    by_name: BTreeMap<PackageName, Package>,
    name_by_filename: HashMap<String, PackageName>,
}

impl Packages {
    pub(crate) fn insert(&mut self, package: Package) -> Option<Package> {
        let filename = package.filename.clone();
        self.name_by_filename
            .insert(filename.clone(), package.name.clone());
        let previous = self.by_name.insert(package.name.clone(), package);
        if let Some(previous) = &previous
            && previous.filename != filename
        {
            self.name_by_filename.remove(&previous.filename);
        }
        previous
    }

    pub(crate) fn get_by_name(&self, name: &str) -> Option<&Package> {
        self.by_name.get(name)
    }

    pub(crate) fn get_by_filename(&self, filename: &str) -> Option<&Package> {
        self.name_by_filename
            .get(filename)
            .and_then(|name| self.by_name.get(name))
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &Package> {
        self.by_name.values()
    }

    pub(crate) fn len(&self) -> usize {
        self.by_name.len()
    }
}
