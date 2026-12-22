use std::collections::HashMap;
use std::collections::VecDeque;
use std::fmt;
use std::str::FromStr;

pub fn part1(input: &str) -> String {
    let clues = parse_clues(input);
    evaluate("SHOVEL", &clues).to_string()
}

pub fn part2(input: &str) -> String {
    let clues = parse_clues(input);
    evaluate("X", &clues).to_string()
}

fn parse_clues<'a>(input: &'a str) -> Vec<Rule<'a>> {
    input
        .lines()
        .flat_map(|line| {
            let rule = Rule::parse(line).unwrap_or_else(|e| panic!("invalid rule {line:?}: {e:?}"));
            if let Rule::Offset { delta, from, name } = rule {
                return vec![
                    rule,
                    Rule::Offset {
                        delta: Point(-delta.0, -delta.1),
                        from: name,
                        name: from,
                    },
                ];
            }
            vec![rule]
        })
        .collect()
}

fn evaluate(seek: &str, rules: &[Rule]) -> Point {
    let mut locations: HashMap<&str, Point> = HashMap::new();
    let mut remaining: VecDeque<&Rule> = rules.iter().collect();

    while !remaining.is_empty() {
        let rule = remaining.pop_front().expect("Should be impossible");
        if locations.contains_key(rule.name()) {
            continue;
        }
        match *rule {
            Rule::At { point, name } => {
                if name == seek {
                    return point;
                }
                locations.insert(name, point);
            }
            Rule::Offset { delta, from, name } => {
                let Some(&start) = locations.get(from) else {
                    remaining.push_back(rule);
                    continue;
                };
                let result = start + delta;
                if name == seek {
                    return result;
                }
                locations.insert(name, result);
            }
            Rule::Between { points, name } => {
                let (Some(&point_a), Some(&point_b)) =
                    (locations.get(points.0), locations.get(points.1))
                else {
                    remaining.push_back(rule);
                    continue;
                };

                let result = Point(
                    (point_a.0 + point_b.0).div_euclid(2),
                    (point_a.1 + point_b.1).div_euclid(2),
                );
                if name == seek {
                    return result;
                }
                locations.insert(name, result);
            }
        }
    }
    Point(0, 0)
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
