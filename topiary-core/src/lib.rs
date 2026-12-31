//! A general code formatter that relies on
//! [Tree-sitter](https://tree-sitter.github.io/tree-sitter/) for language
//! parsing.
//!
//! In order for a language to be supported, there must be a [Tree-sitter
//! grammar](https://tree-sitter.github.io/tree-sitter/#available-parsers)
//! available, and there must be a query file that dictates how that language is
//! to be formatted. We include query files for some languages.
//!
//! More details can be found on
//! [GitHub](https://github.com/topiary/topiary).

use std::{io, sync::Arc};

#[cfg(feature = "log")]
use pretty_assertions::StrComparison;
use rootcause::{prelude::ResultExt, report};
use tree_sitter::Position;

pub use crate::{
    error::{ErrorSpan, FormatterError, SpanAttachment},
    language::Language,
    tree_sitter::{
        CoverageData, InjectionQuery, InjectionSpan, SyntaxNode, TopiaryQuery, Visualisation,
        apply_query, check_query_coverage, collect_injections, parse,
    },
};

mod atom_collection;
mod error;
mod graphviz;
mod language;
mod pretty;
mod tree_sitter;

#[doc(hidden)]
mod macros;

#[doc(hidden)]
pub mod test_utils;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeInformation {
    line_number: u32,
    scope_id: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Capitalisation {
    UpperCase,
    LowerCase,
    #[default]
    Pass,
}

pub mod multi_line_indent {
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct EnforceIndentation {
        pub(crate) start: String,
        pub(crate) end: String,
        pub(crate) last_line_break_significant: bool,
        pub(crate) carriage_return_significant: bool,
        pub(crate) tab_significant: bool,
    }

    #[derive(Clone, Debug, Default, Eq, PartialEq)]
    pub enum MultiLineIndent {
        #[default]
        None,
        MaintainOffset,
        Anchored(usize),
        EnforceIndentation(EnforceIndentation),
    }
}

use multi_line_indent::MultiLineIndent;

/// An atom represents a small piece of the output. We turn Tree-sitter nodes
/// into atoms, and we add white-space atoms where appropriate. The final list
/// of atoms is rendered to the output.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Atom {
    /// We don't allow consecutive `Hardline`, but a `Blankline` will render two
    /// newlines to produce a blank line.
    Blankline,
    /// A "no-op" atom that will not produce any output.
    #[default]
    Empty,
    /// Represents a newline.
    Hardline,
    /// Signals the end of an indentation block.
    IndentEnd,
    /// Signals the start of an indentation block. Any lines between the
    /// beginning and the end will be indented. In single-line constructs where
    /// the beginning and the end occurs on the same line, there will be no
    /// indentation.
    IndentStart,
    /// Represents the contents of a named Tree-sitter node. We track the node id here
    /// as well.
    Leaf {
        content: String,
        id: usize,
        original_position: Position,
        // marks the leaf to be printed on a single line, with no indentation
        single_line_no_indent: bool,
        // If the leaf is multi-line, each line will be indented, not just the first.
        multi_line_indent: MultiLineIndent,
        // Don't trim trailing newline characters if set to true.
        keep_whitespace: bool,
        capitalisation: Capitalisation,
    },
    /// Represents a literal string, such as a semicolon.
    Literal(String),
    /// Represents a softline. It will be turned into a hardline for multi-line
    /// constructs, and either a space or nothing for single-line constructs.
    Softline {
        spaced: bool,
    },
    /// Represents a space. Consecutive spaces are reduced to one before rendering.
    Space,
    /// Represents the destruction of errant spaces. Adjacent consecutive spaces are
    /// reduced to zero before rendering.
    Antispace,
    /// Represents a segment to be deleted.
    // It is a segment, because if one wants to delete a node,
    // it might happen that it contains several leaves.
    DeleteBegin,
    DeleteEnd,

    CaseBegin(Capitalisation),
    CaseEnd,
    /// Indicates the beginning of a scope, use in combination with the
    /// ScopedSoftlines and ScopedConditionals below.
    ScopeBegin(ScopeInformation),
    /// Indicates the end of a scope, use in combination with the
    /// ScopedSoftlines and ScopedConditionals below.
    ScopeEnd(ScopeInformation),
    // Indicates the beginning of a *measuring* scope, that must be related to a "normal" one.
    // Used in combination with ScopedSoftlines and ScopedConditionals below.
    MeasuringScopeBegin(ScopeInformation),
    // Indicates the end of a *measuring* scope, that must be related to a "normal" one.
    // Used in combination with ScopedSoftlines and ScopedConditionals below.
    MeasuringScopeEnd(ScopeInformation),
    /// Scoped commands
    // ScopedSoftline works together with the @{prepend,append}_begin[_measuring]_scope and
    // @{prepend,append}_end[_measuring]_scope query tags. To decide if a scoped softline
    // must be expanded into a hardline, we look at the innermost scope having
    // the corresponding `scope_id`, that encompasses it. We expand the softline
    // if that scope is multi-line.
    // If that scope contains a *measuring* scope with the same `scope_id`, we expand
    // the node iff that *measuring* scope is multi-line.
    // The `id` value is here for technical reasons,
    // it allows tracking of the atom during post-processing.
    ScopedSoftline {
        id: usize,
        scope_id: String,
        spaced: bool,
    },
    /// Represents an atom that must only be output if the associated scope
    /// (or its associated measuring scope, see above) meets the condition
    /// (single-line or multi-line).
    ScopedConditional {
        id: usize,
        scope_id: String,
        condition: ScopeCondition,
        atom: Box<Atom>,
    },
}

impl Atom {
    /// This function is only expected to take spaces and newlines as argument.
    /// It defines the order Blankline > Hardline > Space > Empty.
    pub(crate) fn dominates(&self, other: &Atom) -> bool {
        match self {
            Atom::Empty => false,
            Atom::Space => matches!(other, Atom::Empty),
            Atom::Hardline => matches!(other, Atom::Space | Atom::Empty),
            Atom::Blankline => matches!(other, Atom::Hardline | Atom::Space | Atom::Empty),
            _ => panic!("Unexpected character in is_dominant"),
        }
    }
}

/// Used in `Atom::ScopedConditional` to apply the containing Atoms only if
/// the matched node spans a single line or multiple lines
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeCondition {
    /// The Atom is only applied if the matching node spans exactly one line
    SingleLineOnly,
    /// The Atom is only applied if the matching node spans two or more lines
    MultiLineOnly,
}

/// A convenience wrapper around `std::result::Result<T, FormatterError>`.
pub type FormatterResult<T, E = FormatterError> = Result<T, rootcause::Report<E>>;

/// Resolves an injected language name to a Topiary language definition.
///
/// The input is the language name declared by an injection query's
/// `#set! injection.language` predicate.
///
/// Return `Ok(Some(language))` when the language is available. Return
/// `Ok(None)` when the resolver ran successfully but does not know that
/// language. Return `Err` when resolution failed, for example because a query
/// file, configuration entry, or grammar could not be loaded.
///
/// If a formatting operation encounters a matched injection, both `Ok(None)`
/// and `Err` are hard failures. Callers may pass no resolver only when
/// formatting languages without injection queries, or when using non-formatting
/// operations such as visualisation.
pub type LanguageResolver<'a> = dyn Fn(&str) -> FormatterResult<Option<Arc<Language>>> + 'a;

/// Skip a given stage of the formatting pipeline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkipStage {
    /// Skip host/root language formatting, only format injections.
    HostLanguage,
    /// Skip injection formatting.
    Injections,
}

/// Operations that can be performed by the formatter.
#[derive(Clone, Copy, Debug)]
pub enum Operation {
    /// Formatting is the default operation of the formatter, it applies the
    /// formatting rules defined in the query file and outputs the result
    Format {
        /// If true, skips the idempotence check (where we format twice,
        /// succeeding only if the intermediate and final result are identical)
        skip_idempotence: bool,
        /// If true, Topiary will consider an ERROR as it does a leaf node,
        /// and continues formatting instead of exiting with an error
        tolerate_parsing_errors: bool,
        /// Optionally skip one stage of the pipeline. See [`SkipStage`].
        skip_stage: Option<SkipStage>,
    },
    /// Visualises the parsed file's tree-sitter tree
    Visualise {
        /// Choose the type of visualation Topiary should output
        output_format: Visualisation,
    },
}

/// The function that takes an input and formats, or visualises an output.
///
/// # Errors
///
/// If formatting fails for any reason, a `FormatterError` will be returned.
///
/// # Language injections
///
/// When formatting a language with an injection query, `resolve` must provide
/// definitions for every injected language that can be matched in the input.
/// Matched injections are all-or-nothing: if an injected language cannot be
/// resolved or its captured span cannot be formatted, this function returns an
/// error. Pass `None` only for languages without injection queries, or for
/// operations that do not format.
///
/// # Examples
///
/// ```
/// # tokio_test::block_on(async {
/// use topiary_core::{formatter, Language, FormatterError, TopiaryQuery, Operation};
///
/// let input = "[1,2]".to_string();
/// let mut input = input.as_bytes();
/// let mut output = Vec::new();
///
/// // The grammar is loaded dynamically via `topiary-config` rather than
/// // depending on the `tree-sitter-json` crate directly.
/// let config = topiary_config::Configuration::default();
/// let grammar = config.get_language_cfg("json").unwrap().fetch_grammar().unwrap();
///
/// let language: Language = Language {
///     name: "json".to_owned(),
///     formatting_query: Some(TopiaryQuery::new(&grammar, topiary_queries::json()).unwrap()),
///     grammar,
///     indent: None,
///     injection_query: None,
/// };
///
/// match formatter(&mut input, &mut output, &language, Operation::Format{ skip_idempotence: false, tolerate_parsing_errors: false, skip_stage: None }, None) {
///   Ok(()) => {
///     let formatted = String::from_utf8(output).expect("valid utf-8");
///   }
///   Err(r) => {
///     if let FormatterError::Query(message) = r.current_context() {
///         panic!("Error in query file: {message}");
///     }
///     panic!("An error occurred");
///   }
/// }
/// # }) // end tokio_test
/// ```
pub fn formatter(
    input: &mut impl io::Read,
    output: &mut impl io::Write,
    language: &Language,
    operation: Operation,
    resolve: Option<&LanguageResolver<'_>>,
) -> FormatterResult<()> {
    let content = read_input(input)
        .context_to()
        .attach("Failed to read input contents")?;

    formatter_str(&content, output, language, operation, resolve)
}

/// The function that takes a string slice and formats, or visualises an output.
///
/// # Errors
///
/// If formatting fails for any reason, a `FormatterError` will be returned.
///
/// # Language injections
///
/// See [`formatter`] for the `resolve` argument's semantics.
pub fn formatter_str(
    input: &str,
    output: &mut impl io::Write,
    language: &Language,
    operation: Operation,
    resolve: Option<&LanguageResolver<'_>>,
) -> FormatterResult<()> {
    let tolerate_parsing_errors = match operation {
        Operation::Format {
            tolerate_parsing_errors,
            ..
        } => tolerate_parsing_errors,
        _ => false,
    };

    let tree = tree_sitter::parse(input, &language.grammar, tolerate_parsing_errors)?;

    formatter_tree(tree, input, output, language, operation, resolve)?;

    Ok(())
}

/// The function that takes a tree and formats, or visualises an output.
///
/// # Errors
///
/// If formatting fails for any reason, a `FormatterError` will be returned.
///
/// # Language injections
///
/// See [`formatter`] for the `resolve` argument's semantics.
pub fn formatter_tree(
    tree: topiary_tree_sitter_facade::Tree,
    input_content: &str,
    output: &mut impl io::Write,
    language: &Language,
    operation: Operation,
    resolve: Option<&LanguageResolver<'_>>,
) -> FormatterResult<()> {
    match operation {
        Operation::Format {
            skip_idempotence,
            tolerate_parsing_errors,
            skip_stage,
        } => {
            let spans = match skip_stage {
                Some(SkipStage::HostLanguage) => {
                    crate::debug!("Skipping host formatting; only processing injections");
                    let spans = language.collect_injections(&tree, input_content);
                    let rendered = splice_formatted_injections(
                        input_content,
                        spans,
                        resolve,
                        tolerate_parsing_errors,
                    )?;

                    write!(output, "{rendered}").context_to()?;
                    return Ok(());
                }
                Some(SkipStage::Injections) => Vec::new(),
                None => {
                    crate::debug!("Discovering potentially injected languages");
                    language.collect_injections(&tree, input_content)
                }
            };

            // The host formatting query is required from here on.
            let formatting_query = language
                .formatting_query
                .as_ref()
                .ok_or_else(|| report!(FormatterError::MissingFormattingQuery))?;

            // Create a list of nodes that are injection formatted.
            // These must will be treated as leaves (although, in all likelihood, they already are).
            let injection_leaf_nodes = spans.iter().map(|span| span.node_id);

            // All the work related to tree-sitter and the query is done here
            crate::debug!("Apply Tree-sitter query");

            let mut atoms = tree_sitter::apply_query_tree_with_forced_leaves(
                tree,
                input_content,
                formatting_query,
                injection_leaf_nodes,
            )?;

            rewrite_injected_leaves(&mut atoms, spans, resolve, tolerate_parsing_errors)?;

            // Various post-processing of whitespace
            atoms.post_process();

            // Pretty-print atoms
            crate::debug!("Pretty-print output");
            let rendered = pretty::render(
                &atoms[..],
                // Default to "  " if the language has no indentation specified
                language.indent.as_ref().map_or("  ", |v| v.as_str()),
            )?;

            // Add a final line break if missing
            let rendered = format!("{}\n", rendered.trim());

            if !skip_idempotence {
                idempotence_check(
                    &rendered,
                    language,
                    tolerate_parsing_errors,
                    skip_stage,
                    resolve,
                )?;
            }

            write!(output, "{rendered}").context_to()?;
        }

        Operation::Visualise { output_format } => {
            let root: SyntaxNode = tree.root_node().into();

            match output_format {
                Visualisation::GraphViz => graphviz::write(output, &root).context_to()?,
                Visualisation::Json => serde_json::to_writer(output, &root).context_to()?,
            };
        }
    };
    Ok(())
}

fn rewrite_injected_leaves(
    atoms: &mut atom_collection::AtomCollection,
    spans: Vec<InjectionSpan>,
    resolve: Option<&LanguageResolver<'_>>,
    tolerate_parsing_errors: bool,
) -> FormatterResult<()> {
    for span in spans {
        // If the injected language is unsupported, skip formatting this injection
        // by continuing the loop. This leaves the original, unformatted text intact.
        let Some(inner_language) = resolve_injected_language(resolve, &span.language)? else {
            crate::warn!(
                "Skipping injection for unsupported language: {}",
                span.language
            );
            continue;
        };

        let mut formatted_inner = Vec::new();
        formatter_str(
            span.content,
            &mut formatted_inner,
            &inner_language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors,
                skip_stage: None,
            },
            resolve,
        )?;

        let formatted_inner = String::from_utf8(formatted_inner)
            .context_to()?
            .trim_end_matches('\n')
            .to_owned();

        if !atoms.rewrite_injected_leaf_content(
            span.node_id,
            formatted_inner,
            span.preserve_indent,
        )? {
            return Err(report!(FormatterError::Internal(format!(
                "Could not find leaf for injected {} span",
                span.language
            ))));
        }
    }

    Ok(())
}

/// Splice formatted injection matched content back into the input text at each
/// span's byte range, leaving surrounding bytes as-is.
/// Used when [`SkipStage::RootFmt`] is passed to the formatter.
fn splice_formatted_injections(
    input_content: &str,
    mut spans: Vec<InjectionSpan>,
    resolve: Option<&LanguageResolver<'_>>,
    tolerate_parsing_errors: bool,
) -> FormatterResult<String> {
    let mut atoms = Vec::new();
    let mut cursor = 0;

    // sort by span start so we can splice from left-to-right
    spans.sort_by_key(|s| s.byte_range.start);
    for span in spans {
        if span.byte_range.start < cursor {
            crate::warn!(
                "Overlapping spans detected for language {} at byte {}; skipping",
                span.language,
                span.byte_range.start
            );
            continue;
        }

        let Some(inner_language) = resolve_injected_language(resolve, &span.language)? else {
            crate::warn!(
                "Injection for unsupported language: {}; skipping",
                span.language
            );
            continue;
        };

        let range = trim_trailing_indentation(&span);

        atoms.push(Atom::Literal(input_content[cursor..range.start].to_owned()));

        let mut formatted_inner = Vec::new();
        formatter_str(
            &input_content[range.clone()],
            &mut formatted_inner,
            &inner_language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors,
                skip_stage: None,
            },
            resolve,
        )?;

        // `@injection.preserve_indent` re-anchors the injected content to the
        // host line's indentation and keeps trailing whitespace.
        let (multi_line_indent, keep_whitespace) = match span.preserve_indent {
            Some(column) => (MultiLineIndent::Anchored(column), true),
            None => (MultiLineIndent::None, false),
        };

        atoms.push(Atom::Leaf {
            content: String::from_utf8(formatted_inner).context_to()?,
            id: span.node_id,
            original_position: Position {
                column: 1,
                ..span.position
            },
            single_line_no_indent: false,
            multi_line_indent,
            keep_whitespace,
            capitalisation: Capitalisation::Pass,
        });

        cursor = range.end;
    }

    atoms.push(Atom::Literal(input_content[cursor..].to_owned()));
    pretty::render(&atoms, "")
}

// narrow `span`'s byte range so it stops at its last line break.
fn trim_trailing_indentation(span: &InjectionSpan) -> std::ops::Range<usize> {
    let mut range = span.byte_range.clone();

    if span.preserve_indent.is_some()
        && let Some(last_break) = span.content.rfind('\n')
        && span.content[last_break + 1..]
            .trim_start_matches([' ', '\t'])
            .is_empty()
    {
        range.end = range.start + last_break + 1;
    }

    range
}

/// Resolves a language string from an injection (e.g. "rust" in ```rust) into a `Language`
/// instance.
///
/// Returns `Ok(None)` if the language is not configured or cannot be resolved, allowing the caller
/// to gracefully skip formatting rather than failing the entire formatting operation.
fn resolve_injected_language(
    resolve: Option<&LanguageResolver<'_>>,
    language: &str,
) -> FormatterResult<Option<Arc<Language>>> {
    let Some(resolve) = resolve else {
        return Ok(None);
    };

    match resolve(language) {
        Ok(Some(language_cfg)) => {
            crate::info!("resolved injected language: {language}");
            Ok(Some(language_cfg))
        }
        Ok(None) => Ok(None),
        Err(err)
            if matches!(
                err.current_context(),
                FormatterError::InjectionLanguageResolution { .. }
            ) =>
        {
            Err(err)
        }
        Err(err) => Err(err.context(FormatterError::InjectionLanguageResolution {
            language: language.to_owned(),
        })),
    }
}

/// Simple helper function to read the full content of an io Read stream
fn read_input(input: &mut dyn io::Read) -> Result<String, io::Error> {
    let mut content = String::new();
    input.read_to_string(&mut content)?;
    Ok(content)
}

/// Perform the idempotence check. Given the already formatted content of the
/// file, formats the content again and checks if the two are identical.
/// Result in: `Ok(())`` if the idempotence check succeeded (the content is
/// identical to the formatted content)
///
/// # Errors
///
/// `Err(FormatterError::Idempotence)` if the idempotence check failed
/// `Err(FormatterError::Formatting(...))` if the formatting failed
fn idempotence_check(
    content: &str,
    language: &Language,
    tolerate_parsing_errors: bool,
    skip: Option<SkipStage>,
    resolve: Option<&LanguageResolver<'_>>,
) -> FormatterResult<()> {
    crate::info!("Checking for idempotence ...");

    let mut input = content.as_bytes();
    let mut output = io::BufWriter::new(Vec::new());

    match formatter(
        &mut input,
        &mut output,
        language,
        Operation::Format {
            skip_idempotence: true,
            tolerate_parsing_errors,
            skip_stage: skip,
        },
        resolve,
    ) {
        Ok(()) => {
            let reformatted = output
                .into_inner()
                .context_to()
                .map(String::from_utf8)?
                .context_to()?;

            if content == reformatted {
                Ok(())
            } else {
                {
                    crate::error!("Failed idempotence check");
                    crate::error!("{}", StrComparison::new(content, &reformatted));
                }
                Err(report!(FormatterError::Idempotence))
            }
        }
        Err(report) if matches!(report.current_context(), FormatterError::Parsing) => {
            Err(report.context(FormatterError::IdempotenceParsing))
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use indoc::indoc;
    use test_log::test;

    use crate::{
        FormatterError, InjectionQuery, Language, LanguageResolver, Operation, SpanAttachment,
        TopiaryQuery, formatter, formatter_str, parse, splice_formatted_injections,
        test_utils::pretty_assert_eq,
    };

    fn language(name: &str, formatting_query: &str, injection_query: Option<&str>) -> Language {
        let config = topiary_config::Configuration::default();
        let config_language = config.get_language_cfg(name).unwrap();
        let grammar = config_language.fetch_grammar().unwrap();

        Language {
            name: name.to_owned(),
            formatting_query: Some(TopiaryQuery::new(&grammar, formatting_query).unwrap()),
            injection_query: injection_query
                .map(|query_content| InjectionQuery::new(&grammar, query_content).unwrap()),
            grammar,
            indent: config_language.indent(),
        }
    }

    fn ocamllex_language() -> Language {
        language(
            "ocamllex",
            topiary_queries::ocamllex(),
            Some(topiary_queries::ocamllex_injections()),
        )
    }

    fn ocaml_language() -> Language {
        language("ocaml", topiary_queries::ocaml(), None)
    }

    fn unstable_ocaml_language() -> Language {
        language(
            "ocaml",
            indoc! { r#"
                ((value_name) @append_delimiter
                 (#delimiter! "x"))
            "# },
            None,
        )
    }

    fn rust_language() -> Language {
        language(
            "rust",
            topiary_queries::rust(),
            Some(topiary_queries::rust_injections()),
        )
    }

    fn json_language() -> Language {
        language("json", topiary_queries::json(), None)
    }

    fn json_injection_resolver<'a>() -> Option<&'static LanguageResolver<'a>> {
        Some(&|name| Ok((name == "json").then_some(Arc::new(json_language()))))
    }

    fn markdown_language() -> Language {
        language(
            "markdown",
            topiary_queries::markdown(),
            Some(topiary_queries::markdown_injections()),
        )
    }

    /// Attempt to parse invalid json, expecting a failure
    #[test]
    fn parsing_error_fails_formatting() {
        let mut input = r#"{"foo":{"bar"}}"#.as_bytes();
        let mut output = Vec::new();
        let language = language("json", "(#language! json)", None);

        let mut result = formatter(
            &mut input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            None,
        );

        if let Some(range) = result
            .get_span()
            .and_then(|s| s.range)
            .inspect(|r| println!("{r:?}"))
            && range.start_point().row() == 0
            && range.end_point().row() == 0
        {
            return;
        }
        panic!("Expected a parsing error on line 1, but got {result:?}");
    }

    #[test]
    fn tolerate_parsing_errors() {
        // Contains the invalid object {"bar"   "baz"}. It should be left untouched.
        let mut input = "{\"one\":{\"bar\"   \"baz\"},\"two\":\"bar\"}".as_bytes();
        let expected = "{ \"one\": {\"bar\"   \"baz\"}, \"two\": \"bar\" }\n";

        let mut output = Vec::new();
        let language = language("json", topiary_queries::json(), None);

        formatter(
            &mut input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: true,
                skip_stage: None,
            },
            None,
        )
        .unwrap();

        let formatted = String::from_utf8(output).unwrap();
        crate::debug!("{formatted}");

        pretty_assert_eq(expected, &formatted);
    }

    #[test]
    fn keep_whitespace_preserves_host_leaf_trailing_newline() {
        // `@keep_whitespace` on a host leaf disables the renderer's default
        // trailing-newline trim. `code_fence_content`'s node text ends in the
        // line break that precedes the closing fence.
        let input = indoc! {"
            ```json
            [1,2]
            ```
        "};
        let run = |query: &str| {
            let language = language("markdown", query, None);
            let mut output = Vec::new();
            formatter_str(
                input,
                &mut output,
                &language,
                Operation::Format {
                    skip_idempotence: true,
                    tolerate_parsing_errors: false,
                    skip_stage: None,
                },
                None,
            )
            .unwrap();
            String::from_utf8(output).unwrap()
        };

        // Default: the leaf's trailing newline is trimmed.
        pretty_assert_eq(
            indoc! {"
                ```json[1,2]```
            "},
            &run("(code_fence_content) @leaf"),
        );
        // `@keep_whitespace` keeps it.
        pretty_assert_eq(
            indoc! {"
                ```json[1,2]
                ```
            "},
            &run("(code_fence_content) @leaf @keep_whitespace"),
        );
    }

    #[test]
    fn collect_injections_returns_content_span() {
        let input = indoc! { r#"
            rule token = parse
              | "x" { let values=[1;2;3] in List.map (fun x->x+1) values }
        "# };
        let language = ocamllex_language();
        let tree = parse(input, &language.grammar, false).unwrap();
        let spans = language.collect_injections(&tree, input);

        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].language, "ocaml");
        assert_eq!(
            spans[0].content,
            r#"let values=[1;2;3] in List.map (fun x->x+1) values"#
        );
    }

    #[test]
    fn collect_injections_skips_pattern_without_content_capture() {
        let input = indoc! { r#"
            rule token = parse
              | "x" { let values=[1;2;3] in List.map (fun x->x+1) values }
        "# };
        let mut language = ocamllex_language();
        language.injection_query = Some(
            InjectionQuery::new(
                &language.grammar,
                indoc! {"
                    (ocaml) @injection.language
                "},
            )
            .unwrap(),
        );
        let tree = parse(input, &language.grammar, false).unwrap();
        let spans = language.collect_injections(&tree, input);

        assert!(spans.is_empty());
    }

    #[test]
    fn injection_trailing_newline_preserved() {
        let language = markdown_language();

        let splice_fn = |input| {
            let tree = parse(input, &language.grammar, false).unwrap();
            let spans = language.collect_injections(&tree, input);
            splice_formatted_injections(input, spans, json_injection_resolver(), false).unwrap()
        };

        let fenced = indoc! {"
            ```json
            [ true, false ]
            ```
        "};

        // `@injection.preserve_indent` keeps one trailing newline: the closing fence gets
        // its own line regardless of input layout.
        pretty_assert_eq(
            &splice_fn(indoc! {"
                ```json
                [true, false]```
            "}),
            fenced,
        );
        pretty_assert_eq(
            &splice_fn(indoc! {"
                ```json
                [true, false]
                ```
            "}),
            fenced,
        );
        // extra trailing newlines are not duplicated.
        pretty_assert_eq(
            &splice_fn(indoc! {"
                ```json
                [true, false]

                ```
            "}),
            fenced,
        );

        // indented content keeps its indentation, closing fence included
        pretty_assert_eq(
            &splice_fn(indoc! {"
                1. Step:

                    ```json
                    [1,2]
                    ```
            "}),
            indoc! {"
                1. Step:

                    ```json
                    [ 1, 2 ]
                    ```
            "},
        );
    }

    #[test]
    fn preserve_indent_agrees_across_pipelines() {
        use crate::SkipStage;

        let input = indoc! { r#"
            # t

              ```json
              {"a":1,
              "b":[1,2,3],

              "c":2}
              ```
        "# };
        let expected = indoc! { r#"
            # t

              ```json
              {
                "a": 1,
                "b": [ 1, 2, 3 ],
                "c": 2
              }
              ```
        "# };
        let language = markdown_language();

        let run = |skip_stage| {
            let mut output = Vec::new();
            formatter_str(
                input,
                &mut output,
                &language,
                Operation::Format {
                    skip_idempotence: true,
                    tolerate_parsing_errors: false,
                    skip_stage,
                },
                json_injection_resolver(),
            )
            .unwrap();
            String::from_utf8(output).unwrap()
        };

        pretty_assert_eq(expected, &run(None));
        pretty_assert_eq(expected, &run(Some(SkipStage::HostLanguage)));
    }

    #[test]
    fn collect_injections_captures_preserve_indent() {
        let language = markdown_language();
        let input = indoc! {"
            ```json
            [true, false]
            ```
        "};
        let tree = parse(input, &language.grammar, false).unwrap();
        let spans = language.collect_injections(&tree, input);

        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].preserve_indent, Some(0));
    }

    #[test]
    fn unknown_injection_capture_is_ignored() {
        // A retired/unknown directive must neither fail the query nor activate
        // `preserve_indent`; the content span is still collected.
        let mut language = markdown_language();
        language.injection_query = Some(
            InjectionQuery::new(
                &language.grammar,
                indoc! {"
                    (fenced_code_block
                      (info_string
                        (language) @injection.language
                      )
                      (code_fence_content) @injection.content @keep_whitespace
                    )
                "},
            )
            .unwrap(),
        );
        let input = indoc! {"
            ```json
            [true, false]
            ```
        "};
        let tree = parse(input, &language.grammar, false).unwrap();
        let spans = language.collect_injections(&tree, input);

        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].preserve_indent, None);
    }

    #[test]
    fn unresolved_injection_skips_formatting() {
        let input = indoc! { r#"
            rule token = parse
              | "x" { let values=[1;2;3] in List.map (fun x->x+1) values }
        "# };
        let language = ocamllex_language();
        let mut output = Vec::new();

        let result = formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            None,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn resolver_error_fails_formatting() {
        let input = indoc! { r#"
            rule token = parse
              | "x" { let values=[1;2;3] in List.map (fun x->x+1) values }
        "# };
        let language = ocamllex_language();
        let mut output = Vec::new();

        let result = formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            Some(&|_| {
                Err(rootcause::report!(FormatterError::Query(
                    "resolver failed while loading language".into()
                )))
            }),
        );

        assert!(matches!(
            result,
            Err(ref report)
                if matches!(
                    report.current_context(),
                    FormatterError::InjectionLanguageResolution { language } if language == "ocaml"
                )
        ));
    }

    #[test]
    fn resolved_injection_rewrites_forced_leaf() {
        let input = indoc! { r#"
            rule token = parse
              | "x" { let values=[1;2;3] in List.map (fun x->x+1) values }
        "# };
        let language = ocamllex_language();
        let inner_language: Arc<Language> = Arc::new(ocaml_language());
        let mut output = Vec::new();

        formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            Some(&|name| Ok((name == "ocaml").then_some(inner_language.clone()))),
        )
        .unwrap();

        let formatted = String::from_utf8(output).unwrap();
        pretty_assert_eq(
            indoc! { r#"
                rule token = parse
                  | "x" { let values = [1; 2; 3] in List.map (fun x -> x + 1) values }"# },
            formatted.trim_end(),
        );
    }

    #[test]
    fn injection_without_preserve_indent_is_not_re_anchored() {
        // `@injection.preserve_indent` is opt-in: without it the host leaf's own
        // directives are left untouched, so the inner formatter's column-zero
        // output stays flush left even though the fences are indented.
        let language = language(
            "markdown",
            topiary_queries::markdown(),
            Some(indoc! {"
                (fenced_code_block
                  (info_string
                    (language) @injection.language
                  )
                  (code_fence_content) @injection.content
                )
            "}),
        );
        let input = indoc! { r#"
            # t

              ```json
              {"a":1,
              "b":2}
              ```
        "# };
        let expected = indoc! { r#"
            # t

              ```json
            {
              "a": 1,
              "b": 2
            }
              ```
        "# };
        let mut output = Vec::new();

        formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            json_injection_resolver(),
        )
        .unwrap();

        pretty_assert_eq(expected, &String::from_utf8(output).unwrap());
    }

    #[test]
    fn invalid_injected_source_fails_formatting() {
        let input = indoc! { r#"
            rule token = parse
              | "x" { let x = }
        "# };
        let language = ocamllex_language();
        let inner_language: Arc<Language> = Arc::new(ocaml_language());
        let mut output = Vec::new();

        let result = formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            Some(&|name| Ok((name == "ocaml").then_some(inner_language.clone()))),
        );

        assert!(
            matches!(result, Err(ref report) if report.current_context() == &FormatterError::Parsing)
        );
    }

    #[test]
    fn non_idempotent_injection_fails_outer_idempotence() {
        let input = indoc! { r#"
            rule token = parse
              | "x" { value }
        "# };
        let language = ocamllex_language();
        let inner_language: Arc<Language> = Arc::new(unstable_ocaml_language());
        let mut output = Vec::new();

        let result = formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: false,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            Some(&|name| Ok((name == "ocaml").then_some(inner_language.clone()))),
        );

        assert!(
            matches!(result, Err(ref report) if report.current_context() == &FormatterError::Idempotence)
        );
    }

    const RUST_INJECTIONS_INPUT: &str = indoc! { r#"
        const JSON2: Value
        = json!([
            "foo",
        "bar",
        ]);
    "# };
    #[test]
    fn skip_host_formats_json() {
        use crate::SkipStage;

        let skip_host_expected: &str = indoc! { r#"
            const JSON2: Value
            = json!([
              "foo",
              "bar",
            ]);"# };
        let rust_lang = rust_language();
        let mut output = Vec::new();

        formatter_str(
            RUST_INJECTIONS_INPUT,
            &mut output,
            &rust_lang,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: Some(SkipStage::HostLanguage),
            },
            json_injection_resolver(),
        )
        .unwrap();

        let formatted = String::from_utf8(output).unwrap();
        pretty_assert_eq(skip_host_expected, formatted.trim_end());
    }

    #[test]
    fn skip_injections_formats_rust() {
        use crate::SkipStage;

        // NOTE: skipping injections will still format the JSON
        // because the (macro_invocation) token will be matched in the rust formatting query
        let skip_injections_expected: &str = indoc! { r#"
            const JSON2: Value = json!(["foo",
            "bar",
            ]);"# };
        let rust_lang = rust_language();
        let mut output = Vec::new();

        formatter_str(
            RUST_INJECTIONS_INPUT,
            &mut output,
            &rust_lang,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: Some(SkipStage::Injections),
            },
            json_injection_resolver(),
        )
        .unwrap();

        let formatted = String::from_utf8(output).unwrap();
        pretty_assert_eq(skip_injections_expected, formatted.trim_end());
    }

    #[test]
    fn missing_host_query_ok() {
        use crate::SkipStage;

        let input = indoc! {"
            # Title

            ```json
            [1,2]
            ```
        "};
        let mut language = markdown_language();
        language.formatting_query = None;

        let mut output = Vec::new();

        formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: Some(SkipStage::HostLanguage),
            },
            json_injection_resolver(),
        )
        .unwrap();

        let formatted = String::from_utf8(output).unwrap();
        assert!(formatted.contains("[ 1, 2 ]"));
    }

    #[test]
    fn missing_host_query_err() {
        let input = indoc! {"
            # Title

            ```json
            [1,2]
            ```
        "};
        let mut language = markdown_language();
        language.formatting_query = None;

        let mut output = Vec::new();

        let result = formatter_str(
            input,
            &mut output,
            &language,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            json_injection_resolver(),
        );

        assert!(matches!(
            result,
            Err(ref report) if report.current_context() == &FormatterError::MissingFormattingQuery
        ));
    }
    #[test]
    fn skip_none_formats_all() {
        let skip_none_expected: &str = indoc! { r#"
            const JSON2: Value = json!([
              "foo",
              "bar",
            ]);"# };
        let rust_lang = rust_language();
        let mut output = Vec::new();

        formatter_str(
            RUST_INJECTIONS_INPUT,
            &mut output,
            &rust_lang,
            Operation::Format {
                skip_idempotence: true,
                tolerate_parsing_errors: false,
                skip_stage: None,
            },
            json_injection_resolver(),
        )
        .unwrap();

        let formatted = String::from_utf8(output).unwrap();
        pretty_assert_eq(skip_none_expected, formatted.trim_end());
    }
}
