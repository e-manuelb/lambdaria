//! Where the example runners keep what they reuse between runs.
//!
//! Each track has a variable that names its folder (the `content` workflow
//! sets it). Without it the folder is in the user's cache folder, not in the
//! temporary one: macOS deletes old files there, one by one, which leaves
//! an environment or a module cache half installed.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The cache folder of one track: the value of the variable `var` when set,
/// otherwise [`default_dir`] for `name`. Always absolute when the current
/// folder can be read, because the tools run in other folders.
pub(super) fn cache_dir(var: &str, name: &str) -> PathBuf {
    // Book ch. 12 (environment variables): `var_os` gives an `OsString`, so
    // a path that is not valid UTF-8 is kept as it is.
    resolve(env::var_os(var), || {
        default_dir(
            name,
            cfg!(target_os = "macos"),
            env::var_os("XDG_CACHE_HOME"),
            env::var_os("HOME"),
            &env::temp_dir(),
        )
    })
}

/// The rule of [`cache_dir`], given the variable's value: a set value wins
/// over `default`, and the result is made absolute. An empty value counts as
/// unset: it would name no folder.
// Book ch. 13 (closures): `default` runs only when there is no value.
pub(super) fn resolve(value: Option<OsString>, default: impl FnOnce() -> PathBuf) -> PathBuf {
    let dir = value
        .filter(|value| !value.is_empty())
        .map_or_else(default, PathBuf::from);
    std::path::absolute(&dir).unwrap_or(dir)
}

/// The default cache folder `name`:
///
/// - macOS: `$HOME/Library/Caches/lambdaria/<name>`;
/// - elsewhere: `$XDG_CACHE_HOME/lambdaria/<name>`, or
///   `$HOME/.cache/lambdaria/<name>`;
/// - without a usable (absolute) folder: `lambdaria-<name>-cache` in `temp`.
///
/// Everything it depends on is an argument, so the tests do not have to
/// change the variables of the whole process.
fn default_dir(
    name: &str,
    macos: bool,
    xdg_cache_home: Option<OsString>,
    home: Option<OsString>,
    temp: &Path,
) -> PathBuf {
    // Book ch. 6 (`Option`) and ch. 13 (closures): `filter` turns an empty
    // or relative value into `None`, as if the variable were not set.
    let absolute =
        |value: Option<OsString>| value.map(PathBuf::from).filter(|path| path.is_absolute());
    let base = if macos {
        absolute(home).map(|home| home.join("Library/Caches"))
    } else {
        absolute(xdg_cache_home).or_else(|| absolute(home).map(|home| home.join(".cache")))
    };
    match base {
        Some(base) => base.join("lambdaria").join(name),
        None => temp.join(format!("lambdaria-{name}-cache")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(macos: bool, xdg: Option<&str>, home: Option<&str>) -> PathBuf {
        default_dir(
            "go-examples",
            macos,
            xdg.map(OsString::from),
            home.map(OsString::from),
            Path::new("/tmp"),
        )
    }

    fn fallback() -> PathBuf {
        env::temp_dir().join("default")
    }

    #[test]
    fn a_set_variable_wins_over_the_default() {
        let set = env::temp_dir().join("from the variable");
        assert_eq!(resolve(Some(set.clone().into()), fallback), set);
    }

    #[test]
    fn a_relative_value_becomes_absolute() {
        assert_eq!(
            resolve(Some("some/cache".into()), fallback),
            env::current_dir().unwrap().join("some/cache")
        );
    }

    #[test]
    fn an_unset_variable_uses_the_default() {
        assert_eq!(resolve(None, fallback), fallback());
    }

    #[test]
    fn an_empty_variable_counts_as_unset() {
        assert_eq!(resolve(Some(OsString::new()), fallback), fallback());
    }

    #[test]
    fn macos_uses_library_caches() {
        assert_eq!(
            dir(true, Some("/xdg"), Some("/Users/u")),
            Path::new("/Users/u/Library/Caches/lambdaria/go-examples")
        );
    }

    #[test]
    fn other_unix_uses_xdg_then_home() {
        assert_eq!(
            dir(false, Some("/xdg"), Some("/home/u")),
            Path::new("/xdg/lambdaria/go-examples")
        );
        for xdg in [None, Some(""), Some("relative")] {
            assert_eq!(
                dir(false, xdg, Some("/home/u")),
                Path::new("/home/u/.cache/lambdaria/go-examples"),
                "{xdg:?}"
            );
        }
    }

    #[test]
    fn without_a_usable_home_the_temporary_folder_is_used() {
        for macos in [true, false] {
            for home in [None, Some(""), Some("relative")] {
                assert_eq!(
                    dir(macos, None, home),
                    Path::new("/tmp/lambdaria-go-examples-cache"),
                    "{macos} {home:?}"
                );
            }
        }
    }
}
