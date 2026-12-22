//! What the C and C++ runner does to an output before comparing it (ADR 034,
//! "C and C++"): paths, process ids and addresses that change between runs
//! are replaced, and sanitizer reports are cut to what teaches. Only the
//! lines a tool wrote are touched; what the program prints stays as it is.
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

/// Who wrote the output being normalized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The compiler, the linker, clang-tidy or clang-format: every line is
    /// theirs, except the source lines they quote.
    Tool,
    /// A running program, with the reports a tool may write among its lines.
    Program,
}

/// The header that opens a report of AddressSanitizer or LeakSanitizer (and
/// of a deadly signal under the other sanitizers).
const SANITIZER_HEADER: &str =
    r"^==(\d+|N)==ERROR: (Address|Leak|Thread|UndefinedBehavior)Sanitizer\b";
/// The header of a ThreadSanitizer report.
const THREAD_HEADER: &str = r"^WARNING: ThreadSanitizer: .*\(pid=(\d+|N)\)$";
/// UndefinedBehaviorSanitizer's first line.
const UNDEFINED_HEADER: &str = r"^\S.*:\d+:\d+: runtime error: ";
/// What may follow that line in the same report: notes, with or without an
/// address, and stack frames.
const UNDEFINED_MORE: &str = r"^0x[0-9a-f]+: note: |^\S.*:\d+:\d+: note: |^\s+#\d+ 0x[0-9a-f]+ ";
/// The memory a note with an address shows under it: the bytes, the `^` line
/// and the name of what is there.
const MEMORY_DUMP: &str = concat!(
    r"^\s+(([0-9a-f]{2}|\?\?)( +|$))+$|^\s+\^~*\s*$",
    r"|^\s+(vptr for |invalid vptr)|^<memory cannot be printed>$",
);
/// Reports of one line: a sanitizer's summary or warning, and a libc++
/// hardening assertion, which names a header of the LLVM folder.
const ONE_LINE: &str = concat!(
    r"^SUMMARY: \w+Sanitizer: |^==(\d+|N)==WARNING: \w+Sanitizer",
    r"|^\S.*:\d+: (libc\+\+ Hardening )?assertion .* failed",
);
/// A line Valgrind writes, once its pid is hidden, and the banner and summary
/// lines that show the output is Valgrind's and which pid it has.
const VALGRIND_LINE: &str = r"^(==|--)N(==|--)( |$)";
const VALGRIND_MARK: &str = r"(?m)^==(\d+|N)== (Memcheck, |HEAP SUMMARY:|ERROR SUMMARY: )";
/// A source line quoted by a compiler diagnostic (`    7 |     code`).
const QUOTED_SOURCE: &str = r"^\s*\d* \|( |$)";

/// One line of an output.
// Book ch. 6 (enums): the variant says who wrote the text it holds, so a
// rule for reports cannot reach a program's line by mistake.
enum Line<'a> {
    Program(&'a str),
    Report(&'a str),
}

fn pattern(text: &str) -> Regex {
    Regex::new(text).expect("a valid pattern")
}

/// Says who wrote every line of `text`. The shadow bytes that end an
/// AddressSanitizer report are left out.
// Book ch. 13 (iterators): a `peekable` iterator looks at the next line
// before deciding to take it.
fn split_reports(text: &str, source: Source) -> Vec<Line<'_>> {
    if source == Source::Tool {
        let quoted = pattern(QUOTED_SOURCE);
        return text
            .split('\n')
            .map(|line| {
                if quoted.is_match(line) {
                    Line::Program(line)
                } else {
                    Line::Report(line)
                }
            })
            .collect();
    }
    let sanitizer = pattern(SANITIZER_HEADER);
    let thread = pattern(THREAD_HEADER);
    let undefined = pattern(UNDEFINED_HEADER);
    let undefined_more = pattern(UNDEFINED_MORE);
    let memory_dump = pattern(MEMORY_DUMP);
    let one_line = pattern(ONE_LINE);
    let valgrind = pattern(VALGRIND_MARK)
        .is_match(text)
        .then(|| pattern(VALGRIND_LINE));
    let mut found = Vec::new();
    let mut lines = text.split('\n').peekable();
    while let Some(line) = lines.next() {
        let block_end = if sanitizer.is_match(line) {
            Some("SUMMARY: ")
        } else if thread.is_match(line) {
            Some("SUMMARY: ThreadSanitizer: ")
        } else {
            None
        };
        if let Some(end) = block_end {
            found.push(Line::Report(line));
            for line in lines.by_ref() {
                found.push(Line::Report(line));
                if line.starts_with(end) {
                    break;
                }
            }
            if end == "SUMMARY: " {
                drop_shadow_bytes(&mut lines);
            }
        } else if undefined.is_match(line) {
            found.push(Line::Report(line));
            while let Some(more) = lines.next_if(|more| undefined_more.is_match(more)) {
                found.push(Line::Report(more));
                if more.starts_with("0x") {
                    while let Some(dump) = lines.next_if(|dump| memory_dump.is_match(dump)) {
                        found.push(Line::Report(dump));
                    }
                }
            }
        } else if one_line.is_match(line) || valgrind.as_ref().is_some_and(|v| v.is_match(line)) {
            found.push(Line::Report(line));
        } else {
            found.push(Line::Program(line));
        }
    }
    found
}

/// Writes `N` for the pid of every Valgrind process in `text`, wherever it
/// is: a report line may follow program output that has no final newline. Any
/// other number between `==` is the program's and stays.
fn hide_valgrind_pids(text: &str) -> String {
    let pids: Vec<String> = pattern(VALGRIND_MARK)
        .captures_iter(text)
        .map(|found| found[1].to_string())
        .filter(|pid| pid != "N")
        .collect();
    if pids.is_empty() {
        return text.to_string();
    }
    let pids = format!("(==|--)(?:{})(==|--)", pids.join("|"));
    pattern(&pids).replace_all(text, "${1}N${2}").into_owned()
}

/// Takes what AddressSanitizer writes after its `SUMMARY:` line: the shadow
/// bytes and their legend, or the `==N==HINT:` of errors such as a mismatched
/// `delete`, up to `==N==ABORTING`.
fn drop_shadow_bytes<'a>(lines: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>) {
    let aborting = pattern(r"^==(\d+|N)==ABORTING");
    let hint = pattern(r"^==(\d+|N)==HINT: ");
    let starts = |line: &&str| {
        line.starts_with("Shadow bytes around") || hint.is_match(line) || aborting.is_match(line)
    };
    if lines.peek().is_some_and(starts) {
        for line in lines.by_ref() {
            if aborting.is_match(line) {
                break;
            }
        }
    }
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
fn replace(text: &str, rules: &[(Regex, String)]) -> String {
    rules
        .iter()
        .fold(text.to_string(), |text, (pattern, with)| {
            pattern.replace_all(&text, with.as_str()).into_owned()
        })
}

/// The rules that take folders out of the paths of a tool's line.
fn path_rules(file_name: &str, paths: &Paths) -> Vec<(Regex, String)> {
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
        (format!(r"{folder}(?P<name>{file})\b"), "${before}${name}"),
        (
            format!(r"{folder}include/(?P<name>{HEADERS})\b"),
            "${before}include/${name}",
        ),
        // The program itself, in frames such as `(/tmp/x/app+0x12)`.
        (
            format!(r"{folder}(?P<name>app|tests)\b"),
            "${before}${name}",
        ),
        // The compiler's temporary object files, in linker messages.
        (
            r"(?:/[^/\s:()'`]+)+/([\w.]+)-[0-9a-f]{6}\.o\b".to_string(),
            "${1}.o",
        ),
    ]);
    rules
        .into_iter()
        .map(|(from, to)| (pattern(&from), to.to_string()))
        .collect()
}

/// The whole normalization of one output of `source`, for the file
/// `file_name`.
pub fn normalize_output(text: &str, file_name: &str, paths: &Paths, source: Source) -> String {
    let path_rules = path_rules(file_name, paths);
    // What changes between runs in a sanitizer's or Valgrind's report.
    let run_rules = [
        (r"==\d+==", "==N=="),
        (r"\b(pid|tid)=\d+", "${1}=N"),
        (r" \(BuildId: [0-9a-f]+\)", ""),
        (r"0x[0-9a-fA-F]+", "0x0"),
    ]
    .map(|(from, to)| (pattern(from), to.to_string()));
    // The linker's section offsets are the only addresses a build shows.
    let linker = pattern(r"\(\.text[\w.]*\+0x");
    let banner = pattern(
        r"^==N== (Memcheck, a memory error detector|Copyright \(C\)|Using Valgrind|Command: )",
    );
    let text = match source {
        Source::Program => hide_valgrind_pids(text),
        Source::Tool => text.to_string(),
    };
    let lines = split_reports(&text, source);
    // Book ch. 4 (ownership): the changed lines need an owner that outlives
    // the `Line`s borrowing from it, so they are all made first.
    let changed: Vec<String> = lines
        .iter()
        .map(|line| match line {
            Line::Program(text) => text.to_string(),
            Line::Report(text) => {
                let text = match &paths.llvm {
                    Some(llvm) => text.replace(llvm.as_str(), "$LLVM"),
                    None => text.to_string(),
                };
                let text = replace(&text, &path_rules);
                if source == Source::Program || linker.is_match(&text) {
                    replace(&text, &run_rules)
                } else {
                    text
                }
            }
        })
        .collect();
    let mut kept: Vec<Line> = Vec::new();
    // The empty lines Valgrind writes after its banner go with it.
    let mut in_banner = false;
    for (line, text) in lines.iter().zip(&changed) {
        match line {
            Line::Report(_) if banner.is_match(text) => in_banner = true,
            Line::Report(_) if in_banner && text.trim_end() == "==N==" => {}
            Line::Report(_) => {
                in_banner = false;
                kept.push(Line::Report(text));
            }
            Line::Program(_) => {
                in_banner = false;
                kept.push(Line::Program(text));
            }
        }
    }
    cut_report(&kept, file_name)
}

/// Cuts the stacks of a report: of each stack it keeps the frames in the
/// example's file and the frame that leads into the first of them from
/// outside (the interceptor, such as `in malloc`); every other run of frames
/// becomes one `    ...` line.
fn cut_report(lines: &[Line], file_name: &str) -> String {
    let frame = pattern(r"^\s*#\d+ ");
    let in_file = format!("{file_name}:");
    let is_frame = |line: &Line| matches!(line, Line::Report(text) if frame.is_match(text));
    let mut kept: Vec<String> = Vec::new();
    let mut stack: Vec<&str> = Vec::new();
    for line in lines {
        let (Line::Program(text) | Line::Report(text)) = line;
        if is_frame(line) {
            stack.push(text);
        } else {
            kept.extend(cut_stack(&stack, &in_file));
            stack.clear();
            kept.push(text.to_string());
        }
    }
    kept.extend(cut_stack(&stack, &in_file));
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
        normalize_output(text, "a.c", &Paths::default(), Source::Program)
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
            normalize_output(text, "a.c", &paths, Source::Tool),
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
                normalize_output(&text, "a.c", &paths, Source::Tool),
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
    fn a_hint_after_the_summary_goes_with_aborting() {
        let run = |pid: u32| {
            normalized(&format!(
                "=={pid}==ERROR: AddressSanitizer: alloc-dealloc-mismatch on 0x1\n\
                 SUMMARY: AddressSanitizer: alloc-dealloc-mismatch a.c:1 in main\n\
                 =={pid}==HINT: if you don't care about these errors you may set \
                 ASAN_OPTIONS=alloc_dealloc_mismatch=0\n\
                 =={pid}==ABORTING\nbye pid={pid}"
            ))
        };
        assert_eq!(
            run(111),
            "==N==ERROR: AddressSanitizer: alloc-dealloc-mismatch on 0x0\n\
             SUMMARY: AddressSanitizer: alloc-dealloc-mismatch a.c:1 in main\n\
             bye pid=111"
        );
        assert_eq!(
            run(111).replace("bye pid=111", ""),
            run(222).replace("bye pid=222", "")
        );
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
    fn an_empty_valgrind_line_after_program_output_stays() {
        let text = "==9== Command: ./app\n==9== \nfirst: 1\n==9== \n==9== HEAP SUMMARY:";
        assert_eq!(normalized(text), "first: 1\n==N== \n==N== HEAP SUMMARY:");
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

    #[test]
    fn a_numbered_list_the_program_prints_stays() {
        let text = "#1 Ana\n#2 Bia\n#3 Caio";
        assert_eq!(normalized(text), text);
        assert_ne!(normalized(text), normalized("#1 Ana\n#2 ERRADO\n#9 nada"));
    }

    #[test]
    fn a_pid_the_program_prints_stays() {
        assert_eq!(normalized("pid=4242 tid=7"), "pid=4242 tid=7");
        assert_ne!(normalized("pid=4242"), normalized("pid=1"));
    }

    #[test]
    fn a_path_the_program_prints_stays() {
        assert_eq!(normalized("/usr/local/bin/app"), "/usr/local/bin/app");
        assert_ne!(
            normalized("/usr/local/bin/app"),
            normalized("/opt/errado/app")
        );
        let text = "/opt/x/a.c /opt/x/include/json.hpp /opt/x/y-1f2e3d.o";
        assert_eq!(normalized(text), text);
    }

    #[test]
    fn equals_signs_the_program_prints_stay() {
        for text in ["x==12==y", "==12== total", "(BuildId: ab) 0x1f (.text+0x2)"] {
            assert_eq!(normalized(text), text);
        }
        assert_ne!(normalized("x==12==y"), normalized("x==99==y"));
    }

    #[test]
    fn program_output_around_a_report_stays() {
        let program = "#1 Ana\n#2 Bia\n#3 Caio\npid=4242 at 0x1f /opt/x/app x==12==y";
        for report in [
            "==7==ERROR: AddressSanitizer: x at 0x1\n    #0 0x1 in main a.c:1\n\
             SUMMARY: AddressSanitizer: x a.c:1 in main\n\
             Shadow bytes around the buggy address:\n  0x0c04: fa\n==7==ABORTING",
            "WARNING: ThreadSanitizer: data race (pid=31)\n    #0 main a.c:1\n\
             SUMMARY: ThreadSanitizer: data race a.c:1 in main",
            "a.c:1:2: runtime error: x\n    #0 0x1 in main a.c:1\n\
             SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior a.c:1:2",
            "==7== Invalid read of size 4\n==7==    at 0x1: main (a.c:1)\n\
             ==7== ERROR SUMMARY: 1 errors",
        ] {
            let cut = normalized(&format!("{program}\n{report}\n{program}"));
            assert!(cut.starts_with(&format!("{program}\n")), "{cut}");
            assert!(cut.ends_with(&format!("\n{program}")), "{cut}");
        }
    }

    #[test]
    fn an_undefined_behavior_stack_goes_on_after_the_memory_dump() {
        for note in [
            "0x55aa: note: pointer points here\n 00 00 00  01 00\n             ^ ",
            "0x55aa: note: pointer points here\n<memory cannot be printed>",
            "0x55aa: note: object is of type 'B'\n 00 00  20 1f\n        ^~~~~~~\n        vptr for 'B'",
            "a.c:2:6: note: nonnull attribute specified here",
        ] {
            let text = format!(
                "a.c:5:3: runtime error: x\n{note}\n\
                 \x20   #0 0x1a in main /w/ex-0/a.c:5:3\n\
                 \x20   #1 0x2b in __libc_start_main (/lib/libc.so.6+0x29d8f) (BuildId: ab12)\n\
                 \x20   #2 0x3c in _start (/w/ex-0/app+0x2444) (BuildId: cd34)"
            );
            let cut = normalized(&text);
            assert!(
                cut.ends_with("\n    #0 0x0 in main a.c:5:3\n    ..."),
                "{cut}"
            );
        }
        // Without the note that announces it, such a line is the program's.
        let text = "a.c:5:3: runtime error: x\n 00 0x1f";
        assert!(normalized(text).ends_with("\n 00 0x1f"));
    }

    #[test]
    fn a_valgrind_line_glued_to_program_output_loses_its_pid() {
        let run = |pid: u32| {
            normalized(&format!(
                "=={pid}== Memcheck, a memory error detector\n\
                 done=={pid}== \n=={pid}== HEAP SUMMARY:\n--{pid}-- note"
            ))
        };
        assert_eq!(run(9), "done==N== \n==N== HEAP SUMMARY:\n--N-- note");
        assert_eq!(run(9), run(10));
    }

    #[test]
    fn a_pid_like_the_programs_stays_beside_a_valgrind_report() {
        let run = |printed: u32| {
            normalized(&format!(
                "=={printed}== total\n==7== HEAP SUMMARY:\n==7== ERROR SUMMARY: 0 errors"
            ))
        };
        assert_eq!(
            run(12),
            "==12== total\n==N== HEAP SUMMARY:\n==N== ERROR SUMMARY: 0 errors"
        );
        assert_ne!(run(12), run(99));
    }

    #[test]
    fn a_hardening_assertion_loses_the_llvm_folder() {
        let paths = Paths {
            llvm: Some("/home/r/llvm".to_string()),
            ..Paths::default()
        };
        let text =
            "/home/r/llvm/include/c++/v1/vector:9: libc++ Hardening assertion n < size() failed: x";
        assert_eq!(
            normalize_output(text, "a.c", &paths, Source::Program),
            "$LLVM/include/c++/v1/vector:9: libc++ Hardening assertion n < size() failed: x"
        );
    }

    #[test]
    fn a_source_line_quoted_by_the_compiler_stays() {
        let text = "    7 |     puts(\"/opt/x/app pid=1\");";
        assert_eq!(
            normalize_output(text, "a.c", &Paths::default(), Source::Tool),
            text
        );
    }
}
