use nom::{
    branch::alt,
    bytes::complete::{tag, tag_no_case, take_till, take_while, take_while1},
    character::complete::{char, line_ending, multispace0, not_line_ending, space0, space1},
    combinator::{map, opt, recognize, value},
    multi::{many0, many1, separated_list0},
    sequence::{delimited, pair, preceded, terminated, tuple},
    IResult,
};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Command(Command),
    Label(String),
    Comment(String),
    Empty,
    If(IfStatement),
    For(ForStatement),
    Goto(String),
    Call(CallStatement),
    Set(SetStatement),
    Exit(Option<i32>),
    Pause,
    Rem(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub redirections: Vec<Redirection>,
    pub pipe_to: Option<Box<Command>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Redirection {
    pub kind: RedirectionKind,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RedirectionKind {
    Output,       // >
    Append,       // >>
    Input,        // <
    ErrorOutput,  // 2>
    ErrorAppend,  // 2>>
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfStatement {
    pub negated: bool,
    pub condition: IfCondition,
    pub then_branch: Vec<Statement>,
    pub else_branch: Option<Vec<Statement>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IfCondition {
    ErrorLevel(i32),
    Exist(String),
    StringComparison(String, ComparisonOp, String),
    Defined(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ComparisonOp {
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForStatement {
    pub variable: String,
    pub options: ForOptions,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ForOptions {
    InList(Vec<String>),
    InFiles(String),
    Range { start: i32, step: i32, end: i32 },
    Command(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallStatement {
    pub target: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetStatement {
    pub variable: String,
    pub value: Option<String>,
    pub options: SetOptions,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SetOptions {
    Normal,
    Arithmetic,
    Prompt,
}

pub fn parse_batch_script(input: &str) -> Result<Vec<Statement>, String> {
    let lines = input.lines();
    let mut statements = Vec::new();
    let mut in_block = false;
    let mut block_statements = Vec::new();
    
    for line in lines {
        let trimmed = line.trim();
        
        if trimmed.is_empty() {
            if !in_block {
                statements.push(Statement::Empty);
            }
            continue;
        }
        
        match parse_statement(trimmed) {
            Ok((_, stmt)) => {
                if in_block {
                    block_statements.push(stmt);
                } else {
                    statements.push(stmt);
                }
            }
            Err(e) => return Err(format!("Parse error: {:?}", e)),
        }
    }
    
    Ok(statements)
}

fn parse_statement(input: &str) -> IResult<&str, Statement> {
    alt((
        map(parse_label, Statement::Label),
        map(parse_comment, Statement::Comment),
        map(parse_if, Statement::If),
        map(parse_for, Statement::For),
        map(parse_goto, Statement::Goto),
        map(parse_call, Statement::Call),
        map(parse_set, Statement::Set),
        map(parse_exit, Statement::Exit),
        map(parse_pause, |_| Statement::Pause),
        map(parse_rem, Statement::Rem),
        map(parse_command, Statement::Command),
    ))(input)
}

fn parse_label(input: &str) -> IResult<&str, String> {
    preceded(
        char(':'),
        map(take_while1(|c: char| c.is_alphanumeric() || c == '_'), |s: &str| s.to_string())
    )(input)
}

fn parse_comment(input: &str) -> IResult<&str, String> {
    alt((
        preceded(tag("::"), map(not_line_ending, |s: &str| s.to_string())),
        preceded(tag("REM "), map(not_line_ending, |s: &str| s.to_string())),
    ))(input)
}

fn parse_if(input: &str) -> IResult<&str, IfStatement> {
    let (input, _) = tag_no_case("if")(input)?;
    let (input, _) = space1(input)?;
    let (input, negated) = opt(terminated(tag_no_case("not"), space1))(input)?;
    let (input, condition) = parse_if_condition(input)?;
    let (input, _) = space1(input)?;
    let (input, then_stmt) = parse_command(input)?;
    
    Ok((input, IfStatement {
        negated: negated.is_some(),
        condition,
        then_branch: vec![Statement::Command(then_stmt)],
        else_branch: None,
    }))
}

fn parse_if_condition(input: &str) -> IResult<&str, IfCondition> {
    alt((
        map(
            preceded(tag_no_case("errorlevel"), preceded(space1, parse_number)),
            IfCondition::ErrorLevel
        ),
        map(
            preceded(tag_no_case("exist"), preceded(space1, parse_path)),
            IfCondition::Exist
        ),
        map(
            preceded(tag_no_case("defined"), preceded(space1, parse_variable_name)),
            IfCondition::Defined
        ),
        parse_string_comparison,
    ))(input)
}

fn parse_string_comparison(input: &str) -> IResult<&str, IfCondition> {
    let (input, left) = parse_quoted_or_word(input)?;
    let (input, _) = space0(input)?;
    let (input, op) = parse_comparison_op(input)?;
    let (input, _) = space0(input)?;
    let (input, right) = parse_quoted_or_word(input)?;
    
    Ok((input, IfCondition::StringComparison(left, op, right)))
}

fn parse_comparison_op(input: &str) -> IResult<&str, ComparisonOp> {
    alt((
        value(ComparisonOp::Equal, tag("==")),
        value(ComparisonOp::NotEqual, tag("NEQ")),
        value(ComparisonOp::LessThanOrEqual, tag("LEQ")),
        value(ComparisonOp::GreaterThanOrEqual, tag("GEQ")),
        value(ComparisonOp::LessThan, tag("LSS")),
        value(ComparisonOp::GreaterThan, tag("GTR")),
        value(ComparisonOp::Equal, tag("EQU")),
    ))(input)
}

fn parse_for(input: &str) -> IResult<&str, ForStatement> {
    let (input, _) = tag_no_case("for")(input)?;
    let (input, _) = space1(input)?;
    let (input, options) = opt(parse_for_options)(input)?;
    let (input, _) = space0(input)?;
    let (input, _) = tag("%%")(input)?;
    let (input, var) = parse_variable_name(input)?;
    let (input, _) = space1(input)?;
    let (input, _) = tag_no_case("in")(input)?;
    let (input, _) = space1(input)?;
    let (input, for_options) = parse_for_in_clause(input)?;
    let (input, _) = space1(input)?;
    let (input, _) = tag_no_case("do")(input)?;
    let (input, _) = space1(input)?;
    let (input, body) = parse_command(input)?;
    
    Ok((input, ForStatement {
        variable: var,
        options: for_options,
        body: vec![Statement::Command(body)],
    }))
}

fn parse_for_options(input: &str) -> IResult<&str, String> {
    delimited(
        char('/'),
        take_while1(|c: char| c.is_alphanumeric()),
        space1
    )(input).map(|(i, s)| (i, s.to_string()))
}

fn parse_for_in_clause(input: &str) -> IResult<&str, ForOptions> {
    alt((
        parse_for_range,
        parse_for_command,
        parse_for_files,
        parse_for_list,
    ))(input)
}

fn parse_for_range(input: &str) -> IResult<&str, ForOptions> {
    let (input, _) = char('(')(input)?;
    let (input, start) = parse_number(input)?;
    let (input, _) = char(',')(input)?;
    let (input, step) = parse_number(input)?;
    let (input, _) = char(',')(input)?;
    let (input, end) = parse_number(input)?;
    let (input, _) = char(')')(input)?;
    
    Ok((input, ForOptions::Range { start, step, end }))
}

fn parse_for_command(input: &str) -> IResult<&str, ForOptions> {
    map(
        delimited(
            tag("('"),
            take_till(|c| c == '\''),
            tag("')")
        ),
        |s: &str| ForOptions::Command(s.to_string())
    )(input)
}

fn parse_for_files(input: &str) -> IResult<&str, ForOptions> {
    map(
        delimited(
            char('('),
            take_till(|c| c == ')'),
            char(')')
        ),
        |s: &str| ForOptions::InFiles(s.to_string())
    )(input)
}

fn parse_for_list(input: &str) -> IResult<&str, ForOptions> {
    map(
        delimited(
            char('('),
            separated_list0(space1, parse_quoted_or_word),
            char(')')
        ),
        ForOptions::InList
    )(input)
}

fn parse_goto(input: &str) -> IResult<&str, String> {
    preceded(
        tag_no_case("goto"),
        preceded(
            space1,
            map(take_while1(|c: char| c.is_alphanumeric() || c == '_' || c == ':'), |s: &str| {
                s.trim_start_matches(':').to_string()
            })
        )
    )(input)
}

fn parse_call(input: &str) -> IResult<&str, CallStatement> {
    let (input, _) = tag_no_case("call")(input)?;
    let (input, _) = space1(input)?;
    let (input, target) = parse_quoted_or_word(input)?;
    let (input, args) = many0(preceded(space1, parse_quoted_or_word))(input)?;
    
    Ok((input, CallStatement { target, args }))
}

fn parse_set(input: &str) -> IResult<&str, SetStatement> {
    let (input, _) = tag_no_case("set")(input)?;
    let (input, _) = space0(input)?;
    
    if input.is_empty() {
        return Ok((input, SetStatement {
            variable: String::new(),
            value: None,
            options: SetOptions::Normal,
        }));
    }
    
    let (input, options) = parse_set_options(input)?;
    let (input, _) = space0(input)?;
    
    if let Ok((input, (var, val))) = parse_set_assignment(input) {
        Ok((input, SetStatement {
            variable: var,
            value: Some(val),
            options,
        }))
    } else {
        Ok((input, SetStatement {
            variable: String::new(),
            value: None,
            options,
        }))
    }
}

fn parse_set_options(input: &str) -> IResult<&str, SetOptions> {
    alt((
        value(SetOptions::Arithmetic, tag("/a")),
        value(SetOptions::Prompt, tag("/p")),
        value(SetOptions::Normal, space0),
    ))(input)
}

fn parse_set_assignment(input: &str) -> IResult<&str, (String, String)> {
    let (input, var) = parse_variable_name(input)?;
    let (input, _) = char('=')(input)?;
    let (input, val) = not_line_ending(input)?;
    
    Ok((input, (var, val.to_string())))
}

fn parse_exit(input: &str) -> IResult<&str, Option<i32>> {
    preceded(
        tag_no_case("exit"),
        opt(preceded(
            preceded(space1, tag("/b")),
            opt(preceded(space1, parse_number))
        ))
    )(input).map(|(i, code)| (i, code.flatten()))
}

fn parse_pause(input: &str) -> IResult<&str, ()> {
    value((), tag_no_case("pause"))(input)
}

fn parse_rem(input: &str) -> IResult<&str, String> {
    preceded(
        tag_no_case("rem"),
        preceded(space1, map(not_line_ending, |s: &str| s.to_string()))
    )(input)
}

fn parse_command(input: &str) -> IResult<&str, Command> {
    let (input, echo_off) = opt(char('@'))(input)?;
    let (input, name) = parse_command_name(input)?;
    let (input, args) = many0(preceded(space1, parse_argument))(input)?;
    let (input, redirections) = many0(preceded(space0, parse_redirection))(input)?;
    let (input, pipe_to) = opt(preceded(
        tuple((space0, char('|'), space0)),
        map(parse_command, Box::new)
    ))(input)?;
    
    Ok((input, Command {
        name,
        args,
        redirections,
        pipe_to,
    }))
}

fn parse_command_name(input: &str) -> IResult<&str, String> {
    map(
        take_while1(|c: char| c.is_alphanumeric() || c == '_' || c == '-' || c == '.' || c == '\\' || c == '/'),
        |s: &str| s.to_string()
    )(input)
}

fn parse_argument(input: &str) -> IResult<&str, String> {
    alt((
        parse_quoted_string,
        parse_unquoted_argument,
    ))(input)
}

fn parse_quoted_string(input: &str) -> IResult<&str, String> {
    delimited(
        char('"'),
        map(take_till(|c| c == '"'), |s: &str| s.to_string()),
        char('"')
    )(input)
}

fn parse_unquoted_argument(input: &str) -> IResult<&str, String> {
    map(
        take_while1(|c: char| !c.is_whitespace() && c != '>' && c != '<' && c != '|' && c != '&'),
        |s: &str| s.to_string()
    )(input)
}

fn parse_redirection(input: &str) -> IResult<&str, Redirection> {
    alt((
        map(tuple((tag("2>>"), space0, parse_path)), |(_, _, target)| {
            Redirection { kind: RedirectionKind::ErrorAppend, target }
        }),
        map(tuple((tag("2>"), space0, parse_path)), |(_, _, target)| {
            Redirection { kind: RedirectionKind::ErrorOutput, target }
        }),
        map(tuple((tag(">>"), space0, parse_path)), |(_, _, target)| {
            Redirection { kind: RedirectionKind::Append, target }
        }),
        map(tuple((char('>'), space0, parse_path)), |(_, _, target)| {
            Redirection { kind: RedirectionKind::Output, target }
        }),
        map(tuple((char('<'), space0, parse_path)), |(_, _, target)| {
            Redirection { kind: RedirectionKind::Input, target }
        }),
    ))(input)
}

fn parse_path(input: &str) -> IResult<&str, String> {
    alt((
        parse_quoted_string,
        map(
            take_while1(|c: char| !c.is_whitespace() && c != '>' && c != '<' && c != '|' && c != '&'),
            |s: &str| s.to_string()
        ),
    ))(input)
}

fn parse_quoted_or_word(input: &str) -> IResult<&str, String> {
    alt((
        parse_quoted_string,
        map(take_while1(|c: char| !c.is_whitespace()), |s: &str| s.to_string()),
    ))(input)
}

fn parse_variable_name(input: &str) -> IResult<&str, String> {
    map(
        take_while1(|c: char| c.is_alphanumeric() || c == '_'),
        |s: &str| s.to_string()
    )(input)
}

fn parse_number(input: &str) -> IResult<&str, i32> {
    map(
        recognize(pair(opt(char('-')), take_while1(|c: char| c.is_ascii_digit()))),
        |s: &str| s.parse().unwrap_or(0)
    )(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_echo() {
        let input = "echo Hello World";
        let result = parse_command(input);
        assert!(result.is_ok());
        let (_, cmd) = result.unwrap();
        assert_eq!(cmd.name, "echo");
        assert_eq!(cmd.args, vec!["Hello", "World"]);
    }

    #[test]
    fn test_parse_label() {
        let input = ":start";
        let result = parse_label(input);
        assert!(result.is_ok());
        let (_, label) = result.unwrap();
        assert_eq!(label, "start");
    }

    #[test]
    fn test_parse_if() {
        let input = "if exist file.txt echo Found";
        let result = parse_if(input);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_for() {
        let input = "for %%i in (1 2 3) do echo %%i";
        let result = parse_for(input);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_set() {
        let input = "set VAR=value";
        let result = parse_set(input);
        assert!(result.is_ok());
        let (_, stmt) = result.unwrap();
        assert_eq!(stmt.variable, "VAR");
        assert_eq!(stmt.value, Some("value".to_string()));
    }
}