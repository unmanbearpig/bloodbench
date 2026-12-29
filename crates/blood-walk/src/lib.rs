//! File selection, ordered type rules and ignore-aware traversal.
#![forbid(unsafe_code)]
mod glob;
pub use glob::Glob;
use ignore::{WalkBuilder, overrides::OverrideBuilder};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Options {
    pub hidden: bool,
    pub follow: bool,
    pub one_fs: bool,
    pub max_depth: Option<usize>,
    pub max_size: Option<u64>,
    pub no_ignore: bool,
    pub no_vcs: bool,
    pub no_parent: bool,
    pub no_require_git: bool,
    pub no_dot: bool,
    pub no_exclude: bool,
    pub no_global: bool,
    pub no_files: bool,
    pub ignore_files: Vec<PathBuf>,
    pub globs: Vec<(String, bool)>,
    pub icase: bool,
    pub types: Vec<(String, bool)>,
    pub definitions: Vec<(String, bool)>,
}
struct TypeRule {
    include: bool,
    globs: Vec<(bool, Glob)>,
}
pub struct Filter {
    rules: Vec<TypeRule>,
}
impl Filter {
    pub fn accepts(&self, path: &Path) -> bool {
        let name = path.file_name().unwrap_or_default().as_encoded_bytes();
        let mut yes = !self.rules.iter().any(|r| r.include);
        for t in &self.rules {
            let mut hit = false;
            for (allow, glob) in &t.globs {
                if glob.matches(name) {
                    if !allow {
                        hit = false;
                        break;
                    }
                    hit = true;
                }
            }
            if hit {
                yes = t.include
            }
        }
        yes
    }
}
impl Options {
    pub fn definitions(&self) -> Result<BTreeMap<String, Vec<String>>, String> {
        let mut map = BTreeMap::new();
        for line in include_str!("types.txt").lines() {
            let (name, globs) = line.split_once(": ").expect("built-in type definition");
            map.insert(
                name.to_owned(),
                globs.split(", ").map(str::to_owned).collect::<Vec<_>>(),
            );
        }
        for (s, clear) in &self.definitions {
            if *clear {
                map.remove(s);
                continue;
            }
            let (name, value) = s.split_once(':').ok_or("expected TYPE:GLOB")?;
            if name.is_empty() || value.is_empty() {
                return Err("empty type definition".into());
            }
            let extra = if let Some(names) = value.strip_prefix("include:") {
                let mut v = vec![];
                for key in names.split(',') {
                    v.extend(
                        map.get(key)
                            .ok_or_else(|| format!("unknown type: {key}"))?
                            .iter()
                            .cloned(),
                    )
                }
                v
            } else {
                vec![value.to_owned()]
            };
            map.entry(name.to_owned()).or_default().extend(extra)
        }
        Ok(map)
    }
    pub fn filter(&self) -> Result<Filter, String> {
        let mut rules = vec![];
        if self.types.is_empty() {
            return Ok(Filter { rules });
        }
        let defs = self.definitions()?;
        for (name, inc) in &self.types {
            let groups: Vec<_> = if name == "all" {
                defs.values().collect()
            } else {
                vec![
                    defs.get(name)
                        .ok_or_else(|| format!("unrecognized file type: {name}"))?,
                ]
            };
            for group in groups {
                let mut globs = vec![];
                for g in group {
                    let pattern = g.strip_prefix('!').unwrap_or(g);
                    globs.push((!g.starts_with('!'), Glob::new(pattern, false, false)?))
                }
                rules.push(TypeRule {
                    include: *inc,
                    globs,
                });
            }
        }
        Ok(Filter { rules })
    }
    pub fn accepts(&self, path: &Path, dir: bool) -> Result<bool, String> {
        Ok(dir || self.filter()?.accepts(path))
    }
    fn overrides(&self, root: &Path) -> Result<ignore::overrides::Override, String> {
        let mut b = OverrideBuilder::new(root);
        for (g, ci) in &self.globs {
            b.case_insensitive(*ci || self.icase)
                .map_err(|e| e.to_string())?;
            b.add(g).map_err(|e| e.to_string())?;
        }
        b.build().map_err(|e| e.to_string())
    }
    pub fn validate(&self) -> Result<(), String> {
        if !self.globs.is_empty() {
            self.overrides(Path::new("."))?;
        }
        Ok(())
    }
    pub fn walk(
        &self,
        root: &Path,
    ) -> Result<impl Iterator<Item = Result<PathBuf, String>>, String> {
        let mut w = WalkBuilder::new(root);
        let vcs = !self.no_ignore && !self.no_vcs;
        w.hidden(!self.hidden)
            .follow_links(self.follow)
            .same_file_system(self.one_fs)
            .max_depth(self.max_depth)
            .max_filesize(self.max_size)
            .require_git(!self.no_require_git)
            .parents(!self.no_parent)
            .git_ignore(vcs)
            .git_global(vcs && !self.no_global)
            .git_exclude(vcs && !self.no_exclude)
            .ignore(!self.no_ignore && !self.no_dot)
            .overrides(self.overrides(root)?);
        if !self.no_ignore && !self.no_dot {
            w.add_custom_ignore_filename(".rgignore");
        }
        if !self.no_files {
            for file in &self.ignore_files {
                if let Some(err) = w.add_ignore(file) {
                    return Err(err.to_string());
                }
            }
        }
        let filter = self.filter()?;
        Ok(w.build().filter_map(move |entry| match entry {
            Err(err) => Some(Err(err.to_string())),
            Ok(e) if e.file_type().is_some_and(|t| t.is_file()) && filter.accepts(e.path()) => {
                Some(Ok(e.into_path()))
            }
            _ => None,
        }))
    }
}
