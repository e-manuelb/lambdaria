//! What the C and C++ runner does to a program's output before comparing it
//! (ADR 034, "C and C++"): paths, process ids and addresses that change
//! between runs are replaced, and sanitizer reports are cut to what teaches.
//! The same rules apply to the recorded output, so a lesson may paste what a
//! reader's terminal shows.

use regex::Regex;

/// Where the run's files are, to take their paths out of the output.
#[derive(Debug, Clone, Default)]
pub struct Paths {
    /// The LLVM install, shown as `$LLVM`.
    pub llvm: Option<String>,
    /// The runner's own folders (work and cache), removed as written, so
    /// that spaces, brackets or quotes in their names do not matter.
    pub roots: Vec<String>,
}

/// The pinned headers, which live in an `include/` folder of the example.
const HEADERS: &str = r"doctest\.h|json\.hpp|httplib\.h";

/// The lines of a tool's report (a sanitizer, Valgrind or the linker) that
/// hold addresses, which change between runs. Every other line is what the
/// program printed and stays as it is. The choice is made line by line, so it
/// is the same for stdout or stderr alone and for the two recorded together.
const REPORT_LINE: &str = concat!(
    r"^==N==|runtime error:|^0x[0-9a-f]+: note:|^\s*#\d+ |^SUMMARY: ",
    r"|^(READ|WRITE) of size \d+ at |^0x[0-9a-f]+ is located |^Address 0x[0-9a-f]+ is ",
    r"|^\s+(Previous )?([Aa]tomic )?([Rr]ead|[Ww]rite) of size \d+ at ",
    r"|^\s+Location is |^\s+Mutex M\d+ |\(\.text[\w.]*\+0x",
);

/// Replaces every address of the report lines with `0x0`.
fn zero_addresses(text: &str) -> String {
    let report = Regex::new(REPORT_LINE).expect("a valid pattern");
    let address = Regex::new(r"0x[0-9a-fA-F]+").expect("a valid pattern");
    // Book ch. 13 (iterators): `map` then `collect` rebuilds the text.
    text.split('\n')
        .map(|line| {
            if report.is_match(line) {
                address.replace_all(line, "0x0")
            } else {
                line.into()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The rules that take the runner's folder `root` out of a path: the folder
/// of an example, of a build or of temporary files, under it.
fn root_rules(root: &str) -> [(String, &'static str); 2] {
    let folder = format!(r"{}/(?:ex-\d+|builds/[\w-]+|tmp)/", regex::escape(root));
    [
        // The linker's temporary object files lose their random part.
        (format!(r"{folder}([\w.]+)-[0-9a-f]{{6}}\.o\b"), "${1}.o"),
        (folder, ""),
    ]
}

/// Applies `rules` (pattern, replacement) one after the other.
// Book ch. 13 (iterators): `fold` carries the text through every rule. Each
// `replace_all` returns a `Cow<str>`, borrowed when nothing matched.
fn replace(text: &str, rules: &[(String, &str)]) -> String {
    rules
        .iter()
        .fold(text.to_string(), |text, (pattern, with)| {
            Regex::new(pattern)
                .expect("a valid pattern")
                .replace_all(&text, *with)
                .into_owned()
        })
}

/// The whole normalization of one output, for the file `file_name`.
pub fn normalize_output(text: &str, file_name: &str, paths: &Paths) -> String {
    let text = match &paths.llvm {
        Some(llvm) => text.replace(llvm.as_str(), "$LLVM"),
        None => text.to_string(),
    };
    let file = regex::escape(file_name);
    // Any absolute folder, after the start of the text, a space or a bracket.
    let folder = r#"(?P<before>^|[\s('"`])(?:/[^/\s:()'"`]+)+/"#;
    // The known folders go first, whatever characters they have.
    let mut rules: Vec<(String, &str)> = paths
        .roots
        .iter()
        .flat_map(|root| root_rules(root))
        .collect();
    rules.extend([
        (
            format!(r"(?m){folder}(?P<name>{file})\b"),
            "${before}${name}",
        ),
        (
            format!(r"(?m){folder}include/(?P<name>{HEADERS})\b"),
            "${before}include/${name}",
        ),
        // The program itself, in frames such as `(/tmp/x/app+0x12)`.
        (
            format!(r"(?m){folder}(?P<name>app|tests)\b"),
            "${before}${name}",
        ),
        // The compiler's temporary object files, in linker messages.
        (
            r"(?:/[^/\s:()'`]+)+/([\w.]+)-[0-9a-f]{6}\.o\b".to_string(),
            "${1}.o",
        ),
        (r"==\d+==".to_string(), "==N=="),
        (r"\b(pid|tid)=\d+".to_string(), "${1}=N"),
        (r" \(BuildId: [0-9a-f]+\)".to_string(), ""),
    ]);
    let text = zero_addresses(&replace(&text, &rules));
    cut_report(&drop_valgrind_banner(&text), file_name)
}

/// Drops the lines of Valgrind's banner (name, copyright, command) and the
/// empty lines of its own that follow them.
fn drop_valgrind_banner(text: &str) -> String {
    let banner = Regex::new(
        r"^==N== (Memcheck, a memory error detector|Copyright \(C\)|Using Valgrind|Command: )",
    )
    .expect("a valid pattern");
    let mut lines = Vec::new();
    let mut in_banner = false;
    for line in text.split('\n') {
        if banner.is_match(line) {
            in_banner = true;
        } else if in_banner && line.trim_end() == "==N==" {
            continue;
        } else {
            in_banner = false;
            lines.push(line);
        }
    }
    lines.join("\n")
}

/// Cuts the stacks of a sanitizer report: of each stack it keeps the frames
/// in the example's file and the frame that leads into the first of them
/// from outside (the interceptor, such as `in malloc`); every other run of
/// frames becomes one `    ...` line. Nothing is kept after the `SUMMARY:`
/// line of AddressSanitizer (the shadow bytes and their legend).
fn cut_report(text: &str, file_name: &str) -> String {
    let frame = Regex::new(r"^\s*#\d+ ").expect("a valid pattern");
    let in_file = format!("{file_name}:");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut kept: Vec<String> = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        if !frame.is_match(line) {
            kept.push(line.to_string());
            at += 1;
            if line.starts_with("SUMMARY: AddressSanitizer") {
                break;
            }
            continue;
        }
        // Book ch. 8 (slices) and ch. 13 (iterators): `take_while` measures
        // the stack that starts here.
        let length = lines[at..]
            .iter()
            .take_while(|line| frame.is_match(line))
            .count();
        kept.extend(cut_stack(&lines[at..at + length], &in_file));
        at += length;
    }
    kept.join("\n")
}

fn cut_stack(stack: &[&str], in_file: &str) -> Vec<String> {
    let first = stack.iter().position(|line| line.contains(in_file));
    let keep = |index: usize| match first {
        Some(first) => stack[index].contains(in_file) || index + 1 == first,
        // A stack with no frame of the example keeps its top.
        None => index == 0,
    };
    let mut kept: Vec<String> = Vec::new();
    for (index, line) in stack.iter().enumerate() {
        if keep(index) {
            kept.push((*line).to_string());
        } else if kept.last().is_none_or(|last| last != "    ...") {
            kept.push("    ...".to_string());
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalized(text: &str) -> String {
        normalize_output(text, "a.c", &Paths::default())
    }

    #[test]
    fn paths_are_normalized() {
        let paths = Paths {
            llvm: Some("/home/r/llvm".to_string()),
            ..Paths::default()
        };
        let text = "/tmp/w/ex-0/a.c:7:12: error: x\n/home/r/llvm/include/c++/v1/print:3\n\
                    /tmp/w/ex-0/include/json.hpp:9:1\n/usr/include/stdio.h:1\n\
                    /usr/bin/ld: /tmp/w/tmp/a-1f2e3d.o: in function";
        assert_eq!(
            normalize_output(text, "a.c", &paths),
            "a.c:7:12: error: x\n$LLVM/include/c++/v1/print:3\ninclude/json.hpp:9:1\n\
             /usr/include/stdio.h:1\n/usr/bin/ld: a.o: in function"
        );
    }

    #[test]
    fn known_folders_with_spaces_and_brackets_are_removed() {
        for root in ["/home/a b/c", "/home/x (y)/'q'"] {
            let paths = Paths {
                llvm: None,
                roots: vec![root.to_string()],
            };
            let text = format!(
                "{root}/ex-0/a.c:7:12: error: x\n{root}/ex-0/include/json.hpp:9:1\n\
                 (BuildId: ab) ({root}/builds/tmp-1-0-ff/app+0x1)\n\
                 /usr/bin/ld: {root}/tmp/a-1f2e3d.o: in function"
            );
            assert_eq!(
                normalize_output(&text, "a.c", &paths),
                "a.c:7:12: error: x\ninclude/json.hpp:9:1\n\
                 (BuildId: ab) (app+0x1)\n/usr/bin/ld: a.o: in function",
                "{root}"
            );
        }
    }

    #[test]
    fn program_addresses_stay_beside_a_report() {
        let stdout = "p = 0x1234";
        let stderr = "a.c:3:5: runtime error: load of address 0x55aa\n\
                      0x55aa: note: pointer points here";
        let recorded = normalized(&format!("{stdout}\n{stderr}"));
        assert_eq!(
            recorded,
            format!("{}\n{}", normalized(stdout), normalized(stderr))
        );
        assert_eq!(
            recorded,
            "p = 0x1234\na.c:3:5: runtime error: load of address 0x0\n\
             0x0: note: pointer points here"
        );
    }

    #[test]
    fn pids_and_addresses_are_normalized() {
        let text = "==123==ERROR: AddressSanitizer: x at 0x7ffd12 pc 0xab\n(pid=44) tid=45";
        assert_eq!(
            normalized(text),
            "==N==ERROR: AddressSanitizer: x at 0x0 pc 0x0\n(pid=N) tid=N"
        );
        // A hexadecimal number that the program prints stays.
        assert_eq!(normalized("mask = 0xff"), "mask = 0xff");
    }

    #[test]
    fn asan_report_is_cut_after_summary_and_frames_reduced() {
        let text = "==7==ERROR: AddressSanitizer: heap-use-after-free\n\
             READ of size 4\n\
             \x20   #0 0x1 in main /w/ex-0/a.c:9:5\n\
             \x20   #1 0x2 in __libc_start_call_main (/lib/libc.so.6+0x29d8f) (BuildId: ab12)\n\
             \x20   #2 0x3 in _start (/w/ex-0/app+0x2444)\n\
             \n\
             freed by thread T0 here:\n\
             \x20   #0 0x4 in free (/w/ex-0/app+0x9a)\n\
             \x20   #1 0x5 in main /w/ex-0/a.c:8:5\n\
             \n\
             SUMMARY: AddressSanitizer: heap-use-after-free /w/ex-0/a.c:9:5 in main\n\
             Shadow bytes around the buggy address:\n\
             \x20 0x0c04: fa fa\n\
             ==7==ABORTING";
        let cut = normalized(text);
        assert_eq!(
            cut,
            "==N==ERROR: AddressSanitizer: heap-use-after-free\n\
             READ of size 4\n\
             \x20   #0 0x0 in main a.c:9:5\n\
             \x20   ...\n\
             \n\
             freed by thread T0 here:\n\
             \x20   #0 0x0 in free (app+0x0)\n\
             \x20   #1 0x0 in main a.c:8:5\n\
             \n\
             SUMMARY: AddressSanitizer: heap-use-after-free a.c:9:5 in main"
        );
        // The recorded output goes through the same rules.
        assert_eq!(normalized(&cut), cut);
    }

    #[test]
    fn valgrind_banner_is_dropped() {
        let text = "==9== Memcheck, a memory error detector\n\
                    ==9== Copyright (C) 2002-2022\n\
                    ==9== Using Valgrind-3.22.0 and LibVEX\n\
                    ==9== Command: ./app\n\
                    ==9== \n\
                    ==9== HEAP SUMMARY:\n\
                    ==9== ERROR SUMMARY: 0 errors";
        assert_eq!(
            normalized(text),
            "==N== HEAP SUMMARY:\n==N== ERROR SUMMARY: 0 errors"
        );
    }

    #[test]
    fn tsan_report_is_normalized() {
        let text = "WARNING: ThreadSanitizer: data race (pid=31)\n\
             \x20 Write of size 4 at 0x55 by thread T1:\n\
             \x20   #0 work() /w/ex-0/a.c:5:5 (app+0x1a)\n\
             \x20   #1 std::__thread_proxy /l/thread:1 (app+0x2b)\n\
             SUMMARY: ThreadSanitizer: data race /w/ex-0/a.c:5:5 in work()\n\
             ==================\n\
             ThreadSanitizer: reported 1 warnings";
        assert_eq!(
            normalized(text),
            "WARNING: ThreadSanitizer: data race (pid=N)\n\
             \x20 Write of size 4 at 0x0 by thread T1:\n\
             \x20   #0 work() a.c:5:5 (app+0x0)\n\
             \x20   ...\n\
             SUMMARY: ThreadSanitizer: data race a.c:5:5 in work()\n\
             ==================\n\
             ThreadSanitizer: reported 1 warnings"
        );
    }
}
