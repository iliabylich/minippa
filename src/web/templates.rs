use crate::index::Package;
use askama::Template;

#[derive(Template)]
#[template(path = "list.html")]
pub(crate) struct List<'a> {
    packages: &'a [Package],
}

impl<'a> List<'a> {
    pub(crate) fn render(packages: &'a [Package]) -> String {
        Self { packages }
            .render()
            .unwrap_or_else(|_| unreachable!())
    }
}

#[derive(Template)]
#[template(path = "one.html")]
pub(crate) struct One<'a> {
    name: &'a str,
    packages: &'a [&'a Package],
}

impl<'a> One<'a> {
    pub(crate) fn render(name: &'a str, packages: &'a [&'a Package]) -> String {
        Self { name, packages }
            .render()
            .unwrap_or_else(|_| unreachable!())
    }
}

#[derive(Template)]
#[template(path = "install.sh", escape = "none")]
pub(crate) struct InstallScript<'a> {
    base_url: &'a str,
}

impl<'a> InstallScript<'a> {
    pub(crate) fn render(base_url: &'a str) -> String {
        Self { base_url }
            .render()
            .unwrap_or_else(|_| unreachable!())
    }
}
