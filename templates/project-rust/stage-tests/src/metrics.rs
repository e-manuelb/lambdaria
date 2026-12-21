//! Reads the Prometheus text format that `GET /metrics` answers (stage 7).
//!
//! The format is one sample per line, `name{label="value",...} number`,
//! plus comment lines: `# TYPE name counter` says what kind of metric
//! `name` is, `# HELP name text` describes it. For example:
//!
//! ```text
//! # TYPE http_requests_total counter
//! http_requests_total{method="GET",route="/health",status="200"} 3
//! ```
//!
//! Only what the suites need is read: the samples and the `# TYPE` lines.
//! A timestamp after the number is allowed and ignored.

use std::collections::BTreeMap;

/// One line of numbers: the metric's name, its labels and its value.
#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub name: String,
    /// Sorted by label name, so two samples compare equal whatever the
    /// order the service wrote the labels in.
    pub labels: BTreeMap<String, String>,
    pub value: f64,
}

impl Sample {
    /// The value of one label, if the sample has it.
    pub fn label(&self, name: &str) -> Option<&str> {
        self.labels.get(name).map(String::as_str)
    }

    /// The names of the sample's labels, sorted.
    pub fn label_names(&self) -> Vec<&str> {
        self.labels.keys().map(String::as_str).collect()
    }
}

/// Everything one `GET /metrics` answered.
#[derive(Debug, Clone, Default)]
pub struct Metrics {
    samples: Vec<Sample>,
    types: BTreeMap<String, String>,
}

impl Metrics {
    /// Reads the text format; an error names the line that is wrong.
    pub fn parse(text: &str) -> Result<Metrics, String> {
        let mut metrics = Metrics::default();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            let wrong = |why: &str| format!("line {}: {why}: {line:?}", index + 1);
            if line.is_empty() {
                continue;
            }
            if let Some(comment) = line.strip_prefix('#') {
                let mut words = comment.split_whitespace();
                if words.next() == Some("TYPE") {
                    let name = words.next().ok_or_else(|| wrong("TYPE without a name"))?;
                    let kind = words.next().ok_or_else(|| wrong("TYPE without a type"))?;
                    metrics.types.insert(name.to_string(), kind.to_string());
                }
                continue;
            }
            metrics
                .samples
                .push(parse_sample(line).map_err(|why| wrong(&why))?);
        }
        Ok(metrics)
    }

    /// Every sample, in the order of the text.
    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }

    /// The samples of one metric name, in the order of the text.
    pub fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Sample> + 'a {
        self.samples
            .iter()
            .filter(move |sample| sample.name == name)
    }

    /// What `# TYPE` says `name` is (`counter`, `histogram`, ...).
    pub fn type_of(&self, name: &str) -> Option<&str> {
        self.types.get(name).map(String::as_str)
    }

    /// The value of the sample with this name and exactly these labels, or
    /// `0` when there is none (a counter nobody has touched yet reads `0`).
    pub fn value(&self, name: &str, labels: &[(&str, &str)]) -> f64 {
        let wanted: BTreeMap<String, String> = labels
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        self.named(name)
            .find(|sample| sample.labels == wanted)
            .map_or(0.0, |sample| sample.value)
    }
}

/// `name{a="1",b="2"} 3.5 [timestamp]`, or `name 3.5`.
fn parse_sample(line: &str) -> Result<Sample, String> {
    let name_end = line
        .find(|c: char| c == '{' || c.is_whitespace())
        .ok_or("no value")?;
    let name = &line[..name_end];
    if name.is_empty() {
        return Err("no metric name".into());
    }
    let mut rest = &line[name_end..];
    let mut labels = BTreeMap::new();
    if let Some(after_brace) = rest.strip_prefix('{') {
        rest = parse_labels(after_brace, &mut labels)?;
    }
    let value = rest.split_whitespace().next().ok_or("no value")?;
    Ok(Sample {
        name: name.to_string(),
        labels,
        value: parse_value(value)?,
    })
}

/// Reads `a="1",b="2"}` into `labels` and returns what follows the `}`.
fn parse_labels<'a>(
    mut rest: &'a str,
    labels: &mut BTreeMap<String, String>,
) -> Result<&'a str, String> {
    loop {
        rest = rest.trim_start_matches([' ', ',']);
        if let Some(after) = rest.strip_prefix('}') {
            return Ok(after);
        }
        let (key, after_key) = rest.split_once('=').ok_or("a label without `=`")?;
        let mut chars = after_key
            .strip_prefix('"')
            .ok_or("a label value without quotes")?
            .char_indices();
        let mut value = String::new();
        let end = loop {
            match chars
                .next()
                .ok_or("a label value without its closing quote")?
            {
                (i, '"') => break i,
                // The format escapes three characters: \\, \" and \n.
                (_, '\\') => match chars.next() {
                    Some((_, 'n')) => value.push('\n'),
                    Some((_, c)) => value.push(c),
                    None => return Err("a label value ends in `\\`".into()),
                },
                (_, c) => value.push(c),
            }
        };
        labels.insert(key.trim().to_string(), value);
        rest = &after_key[1 + end + 1..];
    }
}

fn parse_value(text: &str) -> Result<f64, String> {
    match text {
        "+Inf" | "Inf" => Ok(f64::INFINITY),
        "-Inf" => Ok(f64::NEG_INFINITY),
        "NaN" => Ok(f64::NAN),
        _ => text
            .parse()
            .map_err(|_| format!("{text:?} is not a number")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"
# HELP http_requests_total Requests served.
# TYPE http_requests_total counter
http_requests_total{method="GET",route="/tickets/{id}",status="200"} 3
http_requests_total{status="404", route="/tickets/{id}",method="GET"} 1 1700000000000
# TYPE http_request_duration_seconds histogram
http_request_duration_seconds_bucket{le="0.1",method="GET",route="/a"} 2
http_request_duration_seconds_bucket{le="+Inf",method="GET",route="/a"} 4
http_request_duration_seconds_sum{method="GET",route="/a"} 1.5e-1
up 1
odd{text="say \"hi\"\n\\ok"} -Inf
"#;

    #[test]
    fn reads_samples_labels_and_types() {
        let metrics = Metrics::parse(TEXT).unwrap();
        assert_eq!(metrics.samples().len(), 7);
        assert_eq!(metrics.type_of("http_requests_total"), Some("counter"));
        assert_eq!(
            metrics.type_of("http_request_duration_seconds"),
            Some("histogram")
        );
        let ok = [
            ("method", "GET"),
            ("route", "/tickets/{id}"),
            ("status", "200"),
        ];
        assert_eq!(metrics.value("http_requests_total", &ok), 3.0);
        let missing = [
            ("method", "GET"),
            ("route", "/tickets/{id}"),
            ("status", "404"),
        ];
        assert_eq!(metrics.value("http_requests_total", &missing), 1.0);
        assert_eq!(
            metrics.value("http_requests_total", &[("method", "GET")]),
            0.0
        );
        let inf = [("le", "+Inf"), ("method", "GET"), ("route", "/a")];
        assert_eq!(
            metrics.value("http_request_duration_seconds_bucket", &inf),
            4.0
        );
        assert_eq!(
            metrics.value(
                "http_request_duration_seconds_sum",
                &[("method", "GET"), ("route", "/a")]
            ),
            0.15
        );
        assert_eq!(metrics.value("up", &[]), 1.0);
        let odd = metrics.named("odd").next().unwrap();
        assert_eq!(odd.label("text"), Some("say \"hi\"\n\\ok"));
        assert_eq!(odd.value, f64::NEG_INFINITY);
        assert_eq!(
            metrics
                .named("http_requests_total")
                .next()
                .unwrap()
                .label_names(),
            ["method", "route", "status"]
        );
    }

    #[test]
    fn refuses_broken_lines() {
        for bad in [
            "x",
            "x{a=\"1\"",
            "x{a=1} 2",
            "x{a} 2",
            "x 1.2.3",
            "# TYPE",
            "{a=\"1\"} 2",
        ] {
            assert!(Metrics::parse(bad).is_err(), "{bad:?}");
        }
    }
}
