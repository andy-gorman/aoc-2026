use std::collections::HashMap;
use std::fmt;
use std::process;
use std::str::FromStr;

pub fn part1(input: &str) -> String {
    let clues = parse_clues(input);

    let mut cache: HashMap<&str, Point> = HashMap::new();
    evaluate("SHOVEL", &clues, &mut cache).to_string()
}

pub fn part2(input: &str) -> String {
    let clues: HashMap<&str, Rule> = input
        .lines()
        .map(|s| -> (&str, Rule) {
            let result = Rule::parse(s).unwrap_or_else(|e| {
                eprintln!("invalid rule {s:?}: {e:?}");
                process::exit(1);
            });
            (result.name(), result)
        })
        .collect();

    let mut cache: HashMap<&str, Point> = HashMap::new();
    evaluate("X", &clues, &mut cache).to_string()
}

fn parse_clues<'a>(input: &'a str) -> HashMap<&'a str, Rule<'a>> {
    let mut results: HashMap<&str, Rule> = HashMap::new();
    let mut secondary: HashMap<&str, Rule> = HashMap::new();
    input.lines().for_each(|s| {
        let result = Rule::parse(s).unwrap_or_else(|e| {
            eprintln!("invalid rule {s:?}: {e:?}");
            process::exit(1);
        });
        results.insert(result.name(), result);
        // OK I know how to do an if check here, but match feels more ergonomic
        // but its exhaustive. Lets review with an LLM afterwards
        if let Rule::Offset { delta, from, name } = result
            && !results.contains_key(from)
        {
            secondary.insert(
                from,
                Rule::Offset {
                    delta: Point(-delta.0, -delta.1),
                    from: name,
                    name: from,
                },
            );
        } else if let Rule::Between { points, name } = result {
            if (!results.contains_key(points.0) {
            secondary.insert(
                from,
                Rule::Offset {
                    delta: Point(-delta.0, -delta.1),
                    from: name,
                    name: from,
                },
            );
        }
    });
    results
}

fn evaluate<'a>(
    name: &'a str,
    clues: &HashMap<&'a str, Rule<'a>>,
    cache: &mut HashMap<&'a str, Point>,
) -> Point {
    let rule = clues
        .get(name)
        .unwrap_or_else(|| panic!("rule {name:?} does not exist"));

    if let Some(&point) = cache.get(name) {
        return point;
    }

    match rule {
        Rule::At { point, .. } => {
            cache.insert(name, *point);
            *point
        }
        Rule::Offset { delta, from, .. } => {
            let result = evaluate(from, clues, cache) + *delta;
            cache.insert(name, result);
            result
        }
        Rule::Between { points, name } => {
            let point_a = evaluate(points.0, clues, cache);
            let point_b = evaluate(points.1, clues, cache);
            let result = Point(
                (point_a.0 + point_b.0).div_euclid(2),
                (point_a.1 + point_b.1).div_euclid(2),
            );
            cache.insert(name, result);
            result
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point(i32, i32);

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl std::ops::Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point(self.0 + other.0, self.1 + other.1)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParsePointError;

impl FromStr for Point {
    type Err = ParsePointError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').ok_or(ParsePointError)?;
        let x_fromstr = x.parse::<i32>().map_err(|_| ParsePointError)?;
        let y_fromstr = y.parse::<i32>().map_err(|_| ParsePointError)?;

        Ok(Point(x_fromstr, y_fromstr))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Rule<'a> {
    At {
        point: Point,
        name: &'a str,
    },
    Offset {
        delta: Point,
        from: &'a str,
        name: &'a str,
    },
    Between {
        points: (&'a str, &'a str),
        name: &'a str,
    },
}

#[derive(Debug, PartialEq, Eq)]
struct RuleParseError;

impl<'a> Rule<'a> {
    fn parse(s: &'a str) -> Result<Self, RuleParseError> {
        let words: Vec<&str> = s.split_whitespace().collect();

        match words[..] {
            [name, "is", "at", pos] => Ok(Rule::At {
                point: pos.parse().map_err(|_| RuleParseError)?,
                name,
            }),
            [name, "is", coords, "from", from] => Ok(Rule::Offset {
                delta: coords.parse().map_err(|_| RuleParseError)?,
                from,
                name,
            }),
            [name, "is", "between", point_a, "and", point_b] => Ok(Rule::Between {
                points: (point_a, point_b),
                name,
            }),
            _ => Err(RuleParseError),
        }
    }

    fn name(&self) -> &'a str {
        match self {
            Rule::At { name, .. } | Rule::Offset { name, .. } | Rule::Between { name, .. } => name,
        }
    }
}
