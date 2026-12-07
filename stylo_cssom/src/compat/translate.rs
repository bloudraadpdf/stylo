#![allow(clippy::match_same_arms)]
#![allow(clippy::items_after_statements)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::elidable_lifetime_names)]
#![allow(clippy::needless_continue)]
#![allow(clippy::single_match_else)]

use std::borrow::Cow;

use cssparser::{ParseError, Parser, ParserInput, Token};

use super::CompatMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatWarning {
    pub kind: CompatWarningKind,

    pub property: String,

    pub line: u32,

    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompatWarningKind {
    UnknownVendor { required: CompatMode },

    ValueDropped { value: String },

    PropertyDropped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatTranslation<'a> {
    pub rewritten: Cow<'a, str>,

    pub warnings: Vec<CompatWarning>,
}

impl CompatTranslation<'_> {
    pub fn is_borrowed(&self) -> bool {
        matches!(self.rewritten, Cow::Borrowed(_))
    }
}

pub fn translate_compat(css: &str, compat: CompatMode) -> CompatTranslation<'_> {
    translate_compat_with_registrations(
        css,
        compat,
        ColourRegistrationOutput::Append,
        TranslationScope::Stylesheet,
    )
}

/// Translates a declaration list, as a `style` attribute holds it.
pub fn translate_compat_declarations(css: &str, compat: CompatMode) -> CompatTranslation<'_> {
    translate_compat_with_registrations(
        css,
        compat,
        ColourRegistrationOutput::SourceOnly,
        TranslationScope::Declarations,
    )
}

#[derive(Clone, Copy)]
enum TranslationScope {
    Stylesheet,
    Declarations,
}

fn translate_compat_with_registrations<'css>(
    css: &'css str,
    compat: CompatMode,
    registrations: ColourRegistrationOutput<'_>,
    scope: TranslationScope,
) -> CompatTranslation<'css> {
    let grid_lanes_rewritten = rewrite_grid_lanes_properties(css);
    let grid_lanes_working: Cow<'_, str> = match grid_lanes_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => Cow::Borrowed(css),
    };

    let f15_rewritten = rewrite_bd_barcode_kebab_aliases(grid_lanes_working.as_ref());
    let f15_working: Cow<'_, str> = match f15_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => grid_lanes_working,
    };

    let f14_rewritten = rewrite_attr_function_tokens(f15_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match &f14_rewritten {
        Some(owned) => Cow::Owned(owned.clone()),
        None => f15_working,
    };

    let f14_ident_rewritten = rewrite_pdfreactor_attr_ident_type(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match f14_ident_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let from_font_rewritten =
        rewrite_pdfreactor_font_size_adjust_from_font(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match from_font_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let text_scale_down_rewritten =
        rewrite_pdfreactor_text_overflow_scale_down(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match text_scale_down_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let oblique_rewritten = rewrite_pdfreactor_oblique_font_style(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match oblique_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let break_pseudo_rewritten = rewrite_break_pseudo_aliases(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match break_pseudo_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let no_content_rewritten = rewrite_no_content_pseudo_alias(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match no_content_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let dc_rewritten = rewrite_double_colon_structural_pseudo_classes(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match dc_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let page_selector_rewritten =
        rewrite_prince_page_selector_whitespace(f14_working.as_ref(), compat);
    let f14_working: Cow<'_, str> = match page_selector_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };

    let (f2_at_rule_rewritten, mut f2_at_rule_warnings) =
        rewrite_spot_colour_at_rules(f14_working.as_ref(), compat);
    let f2_at_rule_working: Cow<'_, str> = match f2_at_rule_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f14_working,
    };
    let f2_fn_rewritten =
        rewrite_spot_colour_function_tokens(f2_at_rule_working.as_ref(), compat, registrations);
    let f2_fn_working: Cow<'_, str> = match f2_fn_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f2_at_rule_working,
    };

    let cmyk_rewritten = rewrite_print_function_tokens(f2_fn_working.as_ref(), compat);
    let cmyk_working: Cow<'_, str> = match cmyk_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => f2_fn_working,
    };

    let gray_rewritten = rewrite_pdfreactor_gray_function_tokens(cmyk_working.as_ref(), compat);
    let cmyk_working: Cow<'_, str> = match gray_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => cmyk_working,
    };

    let legacy_attr_rewritten = rewrite_pdfreactor_legacy_attr_types(cmyk_working.as_ref(), compat);
    let cmyk_working: Cow<'_, str> = match legacy_attr_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => cmyk_working,
    };

    let string_set_rewritten = rewrite_string_set_keywords(cmyk_working.as_ref(), compat);
    let cmyk_working: Cow<'_, str> = match string_set_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => cmyk_working,
    };

    let page_float_rewritten =
        rewrite_pdfreactor_page_float_keywords(cmyk_working.as_ref(), compat);
    let cmyk_working: Cow<'_, str> = match page_float_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => cmyk_working,
    };

    let marks_bleed_rewritten =
        rewrite_pdfreactor_marks_bleed_keyword(cmyk_working.as_ref(), compat);
    let cmyk_working: Cow<'_, str> = match marks_bleed_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => cmyk_working,
    };

    let page_box_origin_rewritten =
        rewrite_pdfreactor_background_origin(cmyk_working.as_ref(), compat);
    let cmyk_working: Cow<'_, str> = match page_box_origin_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => cmyk_working,
    };

    let a28_rewritten = rewrite_pdfreactor_comment_colour_keywords(cmyk_working.as_ref(), compat);
    let a28_working: Cow<'_, str> = match a28_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => cmyk_working,
    };

    let a27_rewritten = rewrite_pdfreactor_counter_style_aliases(a28_working.as_ref(), compat);
    let a27_working: Cow<'_, str> = match a27_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => a28_working,
    };

    let a26_rewritten = rewrite_pdfreactor_page_relative_unit_aliases(a27_working.as_ref(), compat);
    let a26_working: Cow<'_, str> = match a26_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => a27_working,
    };

    let corner_rewritten =
        rewrite_pdfreactor_corner_margin_box_aliases(a26_working.as_ref(), compat);
    let corner_working: Cow<'_, str> = match corner_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => a26_working,
    };

    let side_rewritten = rewrite_prince_side_margin_box_aliases(corner_working.as_ref(), compat);
    let side_working: Cow<'_, str> = match side_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => corner_working,
    };

    let nth_rewritten = rewrite_pdfreactor_nth_page_pseudo_alias(side_working.as_ref(), compat);
    let nth_working: Cow<'_, str> = match nth_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => side_working,
    };

    let last_rewritten = rewrite_pdfreactor_last_page_pseudo_alias(nth_working.as_ref(), compat);
    let last_working: Cow<'_, str> = match last_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => nth_working,
    };

    let sidenote_area_rewritten =
        rewrite_pdfreactor_outside_sidenote_area(last_working.as_ref(), compat);
    let last_working: Cow<'_, str> = match sidenote_area_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => last_working,
    };

    let supports_rewritten = rewrite_supports_property_probes(last_working.as_ref(), compat);
    let supports_working: Cow<'_, str> = match supports_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => last_working,
    };

    let custom_unset_rewritten =
        rewrite_pdfreactor_custom_property_unset(supports_working.as_ref(), compat);
    let pre_walk_working: Cow<'_, str> = match custom_unset_rewritten {
        Some(owned) => Cow::Owned(owned),
        None => supports_working,
    };

    let (mut warnings, body_rewrites_present, post_walk) = {
        let working: &str = pre_walk_working.as_ref();
        let mut input = ParserInput::new(working);
        let mut parser = Parser::new(&mut input);
        let mut state = TranslateState {
            compat,
            injections: Vec::new(),
            value_replacements: Vec::new(),
            tail_descriptors: Vec::new(),
            warnings: Vec::new(),
            at_page_depth: 0,
            at_footnote_depth: 0,
            at_font_face_depth: 0,
        };
        match scope {
            TranslationScope::Stylesheet => walk_top_level(&mut parser, &mut state, working),
            TranslationScope::Declarations => scan_block(&mut parser, &mut state, working),
        }
        let body_rewrites = !state.injections.is_empty()
            || !state.value_replacements.is_empty()
            || !state.tail_descriptors.is_empty();
        let rewritten = if body_rewrites {
            Some(apply_rewrites(
                working,
                &state.injections,
                &state.value_replacements,
                &state.tail_descriptors,
            ))
        } else {
            None
        };
        (state.warnings, body_rewrites, rewritten)
    };

    warnings.append(&mut f2_at_rule_warnings);

    let rewritten = match (post_walk, pre_walk_working) {
        (Some(owned), _) => Cow::Owned(owned),

        (None, pre) => match pre {
            Cow::Owned(owned) => Cow::Owned(owned),
            Cow::Borrowed(_) => Cow::Borrowed(css),
        },
    };

    let _ = body_rewrites_present;

    CompatTranslation {
        rewritten,
        warnings,
    }
}

pub(crate) fn rewrite_grid_lanes_properties(css: &str) -> Option<String> {
    const FIT_TOLERANCE: &[u8] = b"fit-tolerance";
    const GRID_LANES_PACK: &[u8] = b"grid-lanes-pack";

    if !css
        .as_bytes()
        .windows(FIT_TOLERANCE.len())
        .any(|candidate| candidate.eq_ignore_ascii_case(FIT_TOLERANCE))
        && !css
            .as_bytes()
            .windows(GRID_LANES_PACK.len())
            .any(|candidate| candidate.eq_ignore_ascii_case(GRID_LANES_PACK))
    {
        return None;
    }

    let bytes = css.as_bytes();
    let mut output = String::with_capacity(css.len());
    let mut index = 0;
    let mut changed = false;
    while index < bytes.len() {
        if matches!(bytes[index], b'"' | b'\'') {
            let end = skip_css_string(bytes, index).min(bytes.len());
            output.push_str(&css[index..end]);
            index = end;
            continue;
        }
        if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'*') {
            let comment_end = css[index + 2..]
                .find("*/")
                .map_or(bytes.len(), |offset| index + 2 + offset + 2);
            output.push_str(&css[index..comment_end]);
            index = comment_end;
            continue;
        }

        let projected_property = if bytes[index..]
            .get(..FIT_TOLERANCE.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(FIT_TOLERANCE))
        {
            Some((
                FIT_TOLERANCE.len(),
                "masonry-slack",
                GridLanesProjection::FitTolerance,
            ))
        } else if bytes[index..]
            .get(..GRID_LANES_PACK.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(GRID_LANES_PACK))
        {
            Some((
                GRID_LANES_PACK.len(),
                "grid-auto-flow",
                GridLanesProjection::Packing,
            ))
        } else {
            None
        };
        let property_end = projected_property.map_or(index, |(length, _, _)| index + length);
        let has_property = projected_property.is_some()
            && index
                .checked_sub(1)
                .and_then(|before| bytes.get(before))
                .is_none_or(|before| !is_name_continuation_byte(*before));
        if has_property {
            let mut colon = property_end;
            while bytes.get(colon).is_some_and(u8::is_ascii_whitespace) {
                colon += 1;
            }
            if bytes.get(colon) == Some(&b':') {
                let (_, internal_property, projection_kind) =
                    projected_property.expect("a matched property projects");
                if matches!(projection_kind, GridLanesProjection::FitTolerance) {
                    let value_start = skip_css_trivia(bytes, colon + 1);
                    let projection = [
                        (b"normal".as_slice(), "infinite"),
                        (b"infinite".as_slice(), "auto"),
                    ]
                    .into_iter()
                    .find(|(source, _)| {
                        let value_end = value_start.saturating_add(source.len());
                        bytes
                            .get(value_start..value_end)
                            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(source))
                            && bytes
                                .get(value_end)
                                .is_none_or(|after| !is_name_continuation_byte(*after))
                            && bytes
                                .get(skip_css_trivia(bytes, value_end))
                                .is_none_or(|byte| matches!(byte, b';' | b'}' | b')' | b'!'))
                    });
                    if let Some((source_value, internal_value)) = projection {
                        output.push_str(internal_property);
                        output.push_str(&css[property_end..value_start]);
                        output.push_str(internal_value);
                        index = value_start + source_value.len();
                        changed = true;
                        continue;
                    }
                    let invalid_auto = b"auto";
                    let auto_end = value_start.saturating_add(invalid_auto.len());
                    if bytes
                        .get(value_start..auto_end)
                        .is_some_and(|candidate| candidate.eq_ignore_ascii_case(invalid_auto))
                        && bytes
                            .get(auto_end)
                            .is_none_or(|after| !is_name_continuation_byte(*after))
                    {
                        index = copy_css_character(css, index, &mut output);
                        continue;
                    }
                } else {
                    let value_start = skip_css_trivia(bytes, colon + 1);
                    let source_value = b"normal";
                    let value_end = value_start.saturating_add(source_value.len());
                    let has_normal_value = bytes
                        .get(value_start..value_end)
                        .is_some_and(|candidate| candidate.eq_ignore_ascii_case(source_value))
                        && bytes
                            .get(value_end)
                            .is_none_or(|after| !is_name_continuation_byte(*after));
                    if has_normal_value {
                        let tail = skip_css_trivia(bytes, value_end);
                        if bytes
                            .get(tail)
                            .is_some_and(|byte| !matches!(byte, b';' | b'}' | b')' | b'!'))
                        {
                            index = copy_css_character(css, index, &mut output);
                            continue;
                        }
                        output.push_str(internal_property);
                        output.push_str(&css[property_end..value_start]);
                        output.push_str("row");
                        index = value_end;
                        changed = true;
                        continue;
                    }
                    let dense_value = b"dense";
                    let dense_end = value_start.saturating_add(dense_value.len());
                    let has_dense_value = bytes
                        .get(value_start..dense_end)
                        .is_some_and(|candidate| candidate.eq_ignore_ascii_case(dense_value))
                        && bytes
                            .get(dense_end)
                            .is_none_or(|after| !is_name_continuation_byte(*after));
                    let tail = skip_css_trivia(bytes, dense_end);
                    if !has_dense_value
                        || bytes
                            .get(tail)
                            .is_some_and(|byte| !matches!(byte, b';' | b'}' | b')' | b'!'))
                    {
                        index = copy_css_character(css, index, &mut output);
                        continue;
                    }
                }
                output.push_str(internal_property);
                index = property_end;
                changed = true;
                continue;
            }
        }

        index = copy_css_character(css, index, &mut output);
    }
    changed.then_some(output)
}

#[derive(Clone, Copy)]
enum GridLanesProjection {
    FitTolerance,
    Packing,
}

fn copy_css_character(css: &str, index: usize, output: &mut String) -> usize {
    let character = css[index..]
        .chars()
        .next()
        .expect("the lexical Grid 3 property projection retains a character boundary");
    output.push(character);
    index + character.len_utf8()
}

fn skip_css_trivia(bytes: &[u8], mut index: usize) -> usize {
    loop {
        while bytes.get(index).is_some_and(u8::is_ascii_whitespace) {
            index += 1;
        }
        if bytes.get(index..index.saturating_add(2)) != Some(b"/*") {
            return index;
        }
        index += 2;
        while bytes
            .get(index..index.saturating_add(2))
            .is_some_and(|pair| pair != b"*/")
        {
            index += 1;
        }
        if bytes.get(index..index.saturating_add(2)) != Some(b"*/") {
            return bytes.len();
        }
        index += 2;
    }
}

fn skip_css_string(bytes: &[u8], start: usize) -> usize {
    let quote = bytes[start];
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            92 => i += 2,
            b'\n' => return i,
            b if b == quote => return i + 1,
            _ => i += 1,
        }
    }
    i
}

fn rewrite_bd_barcode_kebab_aliases(css: &str) -> Option<String> {
    let bytes = css.as_bytes();
    const BD_MARKER: &[u8] = b"-bd-barcode-type";
    const RO_MARKER: &[u8] = b"-ro-barcode-type";
    let has_marker = bytes
        .windows(BD_MARKER.len())
        .any(|w| w.eq_ignore_ascii_case(BD_MARKER))
        || bytes
            .windows(RO_MARKER.len())
            .any(|w| w.eq_ignore_ascii_case(RO_MARKER));
    if !has_marker {
        return None;
    }

    const REWRITES: &[(&[u8], &str)] = &[
        (b"usps-onecode", "usps-intelligent-mail"),
        (b"databar stacked", "data-bar-stacked"),
        (b"databar-limited", "data-bar-limited"),
        (b"dp-leitcode", "deutsche-post-leitcode"),
        (b"codablockf", "codablock-f"),
        (b"kixcode", "kix"),
        (b"auspost", "australia-post"),
        (b"microqr", "micro-qr"),
        (b"code2of5 interleaved", "itf"),
        (b"aztec-code", "aztec"),
        (b"code-128", "code128"),
        (b"logmars", "logmars"),
        (b"code-39", "code39"),
        (b"code-93", "code93"),
        (b"ean-13", "ean13"),
        (b"itf14", "itf14"),
        (b"ean-8", "ean8"),
        (b"upc-a", "upca"),
        (b"upc-e", "upce"),
        (b"qrcode", "qr-code"),
        (b"maxicode mode-4", "maxi-code"),
        (b"maxicode", "maxi-code"),
    ];

    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut changed = false;

    while i < bytes.len() {
        let matched_marker = [BD_MARKER, RO_MARKER].into_iter().find_map(|m| {
            (bytes.len() >= i + m.len()
                && bytes[i..i + m.len()].eq_ignore_ascii_case(m)
                && bytes
                    .get(i + m.len())
                    .is_none_or(|b| !is_name_continuation_byte(*b)))
            .then_some(m.len())
        });
        let Some(marker_len) = matched_marker else {
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        };

        out.push_str(&css[i..i + marker_len]);
        i += marker_len;

        let value_start = {
            let mut j = i;
            while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b':' {
                Some(j + 1)
            } else {
                None
            }
        };
        let Some(value_start) = value_start else {
            continue;
        };
        out.push_str(&css[i..value_start]);

        let mut k = value_start;
        while k < bytes.len() && bytes[k] != b';' && bytes[k] != b'}' {
            let mut matched = None;
            for (needle, replacement) in REWRITES {
                if bytes.len() >= k + needle.len()
                    && bytes[k..k + needle.len()].eq_ignore_ascii_case(needle)
                    && bytes
                        .get(k + needle.len())
                        .is_none_or(|b| !is_name_continuation_byte(*b))
                {
                    matched = Some((needle.len(), *replacement));
                    break;
                }
            }
            if let Some((consumed, replacement)) = matched {
                out.push_str(replacement);
                k += consumed;
                changed = true;
            } else {
                let Some(ch) = css[k..].chars().next() else {
                    break;
                };
                out.push(ch);
                k += ch.len_utf8();
            }
        }
        i = k;
    }

    changed.then_some(out)
}

fn rewrite_attr_function_tokens(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    let has_attr = css
        .as_bytes()
        .windows("-ro-attr".len())
        .any(|w| w.eq_ignore_ascii_case(b"-ro-attr"));
    let has_counter_offset = css
        .as_bytes()
        .windows("-ro-counter-offset".len())
        .any(|w| w.eq_ignore_ascii_case(b"-ro-counter-offset"));
    if !has_attr && !has_counter_offset {
        return None;
    }
    let mut out = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    let mut changed = false;
    while i < bytes.len() {
        let rest = &css[i..];
        let lower_n = rest
            .as_bytes()
            .iter()
            .take("-ro-counter-offset(".len().max("-ro-attr-ancestor(".len()))
            .map(u8::to_ascii_lowercase)
            .collect::<Vec<u8>>();
        if lower_n.starts_with(b"-ro-attr-ancestor(") {
            out.push_str("-bd-attr-ancestor(");
            i += "-ro-attr-ancestor(".len();
            changed = true;
            continue;
        }
        if lower_n.starts_with(b"-ro-attr(") {
            i += "-ro-attr(".len();
            let arguments = css[i..]
                .split_once(')')
                .map_or(&css[i..], |(arguments, _)| arguments);
            let ancestor = arguments
                .split_once(',')
                .is_some_and(|(_, scope)| scope.trim().eq_ignore_ascii_case("ancestor"));
            out.push_str(if ancestor { "-bd-attr(" } else { "attr(" });
            changed = true;
            continue;
        }
        if lower_n.starts_with(b"-ro-counter-offset(") {
            out.push_str("-bd-counter-offset(");
            i += "-ro-counter-offset(".len();
            changed = true;
            continue;
        }

        let Some(ch) = rest.chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn rewrite_pdfreactor_attr_ident_type(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const ALIASES: &[(&[u8], &str)] = &[(b"-ro-ident", "-bd-ident")];
    rewrite_case_insensitive_aliases(css, ALIASES, ident_alias_boundary)
}

fn rewrite_break_pseudo_aliases(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    if !css
        .as_bytes()
        .windows("-ro-".len())
        .any(|w| w.eq_ignore_ascii_case(b"-ro-"))
    {
        return None;
    }

    const ALIASES: &[(&[u8], &str)] = &[
        (b"-ro-footnote-area", "-bd-footnote-area"),
        (b"-ro-before-break", "-bd-before-break"),
        (b"-ro-after-break", "-bd-after-break"),
    ];
    let mut out = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    let mut changed = false;
    'outer: while i < bytes.len() {
        let rest = &css[i..];
        for (alias, replacement) in ALIASES {
            if rest.len() < alias.len() {
                continue;
            }
            if rest.as_bytes()[..alias.len()].eq_ignore_ascii_case(alias)
                && !rest
                    .as_bytes()
                    .get(alias.len())
                    .copied()
                    .is_some_and(is_name_continuation_byte)
            {
                out.push_str(replacement);
                i += alias.len();
                changed = true;
                continue 'outer;
            }
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn rewrite_supports_property_probes(css: &str, compat: CompatMode) -> Option<String> {
    if matches!(compat, CompatMode::None | CompatMode::WeasyPrint) {
        return None;
    }
    const AT_SUPPORTS: &[u8] = b"@supports";
    let bytes = css.as_bytes();
    if !bytes
        .windows(AT_SUPPORTS.len())
        .any(|w| w.eq_ignore_ascii_case(AT_SUPPORTS))
    {
        return None;
    }

    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut changed = false;
    while i < bytes.len() {
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            let mut k = i + 1;
            while k < bytes.len() {
                if bytes[k] == 92 {
                    k = (k + 2).min(bytes.len());
                    continue;
                }
                if bytes[k] == quote {
                    k += 1;
                    break;
                }
                k += 1;
            }
            out.push_str(&css[i..k]);
            i = k;
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let close = css[i + 2..]
                .find("*/")
                .map_or(bytes.len(), |p| i + 2 + p + 2);
            out.push_str(&css[i..close]);
            i = close;
            continue;
        }
        let rest = &bytes[i..];
        let is_at_supports = rest.len() >= AT_SUPPORTS.len()
            && rest[..AT_SUPPORTS.len()].eq_ignore_ascii_case(AT_SUPPORTS)
            && !rest
                .get(AT_SUPPORTS.len())
                .copied()
                .is_some_and(is_name_continuation_byte);
        if !is_at_supports {
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }

        let prelude_start = i + AT_SUPPORTS.len();
        let prelude_end = bytes[prelude_start..]
            .iter()
            .position(|&b| b == b'{')
            .map_or(bytes.len(), |p| prelude_start + p);
        out.push_str(&css[i..prelude_start]);
        out.push_str(&rewrite_probes_in_supports_prelude(
            &css[prelude_start..prelude_end],
            compat,
            &mut changed,
        ));
        i = prelude_end;
    }
    changed.then_some(out)
}

fn rewrite_pdfreactor_custom_property_unset(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut changed = false;
    while i < bytes.len() {
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            let mut k = i + 1;
            while k < bytes.len() {
                if bytes[k] == 92 {
                    k = (k + 2).min(bytes.len());
                    continue;
                }
                if bytes[k] == quote {
                    k += 1;
                    break;
                }
                k += 1;
            }
            out.push_str(&css[i..k]);
            i = k;
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let close = css[i + 2..]
                .find("*/")
                .map_or(bytes.len(), |p| i + 2 + p + 2);
            out.push_str(&css[i..close]);
            i = close;
            continue;
        }
        if bytes[i] == b'-' && bytes.get(i + 1) == Some(&b'-') {
            let mut j = i + 2;
            while j < bytes.len() && is_name_continuation_byte(bytes[j]) {
                j += 1;
            }
            let name_end = j;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if name_end > i + 2 && j < bytes.len() && bytes[j] == b':' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                const UNSET: &[u8] = b"unset";
                let value_end = j + UNSET.len();
                if value_end <= bytes.len() && bytes[j..value_end].eq_ignore_ascii_case(UNSET) {
                    let mut t = value_end;
                    while t < bytes.len() && bytes[t].is_ascii_whitespace() {
                        t += 1;
                    }
                    let terminated = t >= bytes.len() || matches!(bytes[t], b';' | b'}' | b'!');
                    if terminated {
                        out.push_str(&css[i..j]);
                        out.push_str("initial");
                        i = value_end;
                        changed = true;
                        continue;
                    }
                }
            }
        }
        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn rewrite_probes_in_supports_prelude(
    prelude: &str,
    compat: CompatMode,
    changed: &mut bool,
) -> String {
    let bytes = prelude.as_bytes();
    let mut out = String::with_capacity(prelude.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'(' {
            let Some(ch) = prelude[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }

        let mut j = i + 1;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        let name_start = j;
        while j < bytes.len() && is_name_continuation_byte(bytes[j]) {
            j += 1;
        }
        let name_end = j;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if name_end == name_start || j >= bytes.len() || bytes[j] != b':' {
            out.push('(');
            i += 1;
            continue;
        }
        let value_start = j + 1;
        let mut depth = 0usize;
        let mut k = value_start;
        while k < bytes.len() {
            match bytes[k] {
                b'(' => depth += 1,
                b')' => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                },
                _ => {},
            }
            k += 1;
        }
        if k >= bytes.len() {
            out.push('(');
            i += 1;
            continue;
        }
        let lower_name = prelude[name_start..name_end].to_ascii_lowercase();
        let raw_value = &prelude[value_start..k];
        if engine_ignores_declaration(compat, &lower_name, raw_value) {
            out.push_str("(not (--bd-compat-satisfied: 1))");
            *changed = true;
            i = k + 1;
            continue;
        }
        if required_compat_for(&lower_name) != Some(compat) {
            out.push_str(&prelude[i..=k]);
            i = k + 1;
            continue;
        }
        match translate_property(&lower_name, raw_value) {
            Translated::Native {
                native_property,
                native_value,
            } => {
                out.push('(');
                out.push_str(native_property);
                out.push_str(": ");
                out.push_str(&native_value);
                out.push(')');
                *changed = true;
            },
            Translated::Natives(pairs) if !pairs.is_empty() => {
                out.push('(');
                for (idx, (native_property, native_value)) in pairs.iter().enumerate() {
                    if idx > 0 {
                        out.push_str(" and ");
                    }
                    out.push('(');
                    out.push_str(native_property);
                    out.push_str(": ");
                    out.push_str(native_value);
                    out.push(')');
                }
                out.push(')');
                *changed = true;
            },
            Translated::Satisfied => {
                out.push_str("(--bd-compat-satisfied: 1)");
                *changed = true;
            },
            Translated::Natives(_) | Translated::ValueDropped | Translated::PropertyDropped => {
                out.push_str(&prelude[i..=k]);
            },
        }
        i = k + 1;
    }
    out
}

fn rewrite_no_content_pseudo_alias(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const ALIAS: &[u8] = b":-ro-no-content";
    const REPLACEMENT: &str = ":-bd-no-content";
    if !css
        .as_bytes()
        .windows(ALIAS.len())
        .any(|w| w.eq_ignore_ascii_case(ALIAS))
    {
        return None;
    }
    let mut out = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    let mut changed = false;
    while i < bytes.len() {
        let rest = &css[i..];
        if rest.len() >= ALIAS.len()
            && rest.as_bytes()[..ALIAS.len()].eq_ignore_ascii_case(ALIAS)
            && !rest
                .as_bytes()
                .get(ALIAS.len())
                .copied()
                .is_some_and(is_name_continuation_byte)
        {
            let preceding_is_colon = i > 0 && bytes[i - 1] == b':';
            if !preceding_is_colon {
                out.push_str(REPLACEMENT);
                i += ALIAS.len();
                changed = true;
                continue;
            }
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn rewrite_double_colon_structural_pseudo_classes(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    if !css.contains("::") {
        return None;
    }
    const NAMES: &[&str] = &[
        "first-child",
        "last-child",
        "only-child",
        "nth-child",
        "nth-last-child",
        "first-of-type",
        "last-of-type",
        "only-of-type",
        "nth-of-type",
        "nth-last-of-type",
        "empty",
        "root",
    ];
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0;
    let mut changed = false;
    while i < bytes.len() {
        if bytes[i] == b':' && bytes.get(i + 1) == Some(&b':') {
            let after = &css[i + 2..];
            let matched = NAMES.iter().find(|name| {
                after.len() >= name.len()
                    && after.as_bytes()[..name.len()].eq_ignore_ascii_case(name.as_bytes())
                    && !after
                        .as_bytes()
                        .get(name.len())
                        .copied()
                        .is_some_and(is_name_continuation_byte)
            });
            if let Some(name) = matched {
                out.push(':');
                out.push_str(&css[i + 2..i + 2 + name.len()]);
                i += 2 + name.len();
                changed = true;
                continue;
            }
        }
        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn rewrite_case_insensitive_aliases(
    css: &str,
    aliases: &[(&[u8], &str)],
    boundary_matches: impl Fn(&[u8], usize, usize) -> bool,
) -> Option<String> {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0;
    let mut changed = false;
    'outer: while i < bytes.len() {
        let rest = &css[i..];
        for (alias, replacement) in aliases {
            if rest.len() < alias.len()
                || !rest.as_bytes()[..alias.len()].eq_ignore_ascii_case(alias)
                || !boundary_matches(bytes, i, alias.len())
            {
                continue;
            }
            out.push_str(replacement);
            i += alias.len();
            changed = true;
            continue 'outer;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn ident_alias_boundary(bytes: &[u8], at: usize, alias_len: usize) -> bool {
    !bytes
        .get(at + alias_len)
        .copied()
        .is_some_and(is_name_continuation_byte)
        && (at == 0 || !is_name_continuation_byte(bytes[at - 1]))
}

fn rewrite_pdfreactor_comment_colour_keywords(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }

    const ALIASES: &[(&[u8], &str)] = &[
        (b"-ro-comment-highlight", "#FFFF0B"),
        (b"-ro-comment-underline", "#23FF06"),
        (b"-ro-comment-strikeout", "#FB0007"),
    ];
    let bytes = css.as_bytes();

    let has_marker = bytes
        .windows("-ro-comment-".len())
        .any(|w| w.eq_ignore_ascii_case(b"-ro-comment-"));
    if !has_marker {
        return None;
    }
    rewrite_case_insensitive_aliases(css, ALIASES, ident_alias_boundary)
}

fn rewrite_pdfreactor_counter_style_aliases(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const ALIASES: &[(&[u8], &str)] = &[
        (b"-ro-spelled-out-en-ordinal", "bd-spelled-out-en-ordinal"),
        (b"-ro-spelled-out-en", "bd-spelled-out-en"),
        (b"-ro-spelled-out-de", "bd-spelled-out-de"),
        (b"-ro-spelled-out-fr", "bd-spelled-out-fr"),
    ];
    let bytes = css.as_bytes();

    let has_spelled = bytes
        .windows("-ro-spelled-out-".len())
        .any(|w| w.eq_ignore_ascii_case(b"-ro-spelled-out-"));
    if !has_spelled {
        return None;
    }
    rewrite_case_insensitive_aliases(css, ALIASES, ident_alias_boundary)
}

fn rewrite_pdfreactor_page_relative_unit_aliases(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }

    const ALIASES: &[(&[u8], &str)] = &[
        (b"-ro-pmin", "-bd-pmin"),
        (b"-ro-pmax", "-bd-pmax"),
        (b"-ro-bmin", "-bd-bmin"),
        (b"-ro-bmax", "-bd-bmax"),
        (b"-ro-pw", "-bd-pw"),
        (b"-ro-ph", "-bd-ph"),
        (b"-ro-pi", "-bd-pi"),
        (b"-ro-pb", "-bd-pb"),
        (b"-ro-bw", "-bd-bw"),
        (b"-ro-bh", "-bd-bh"),
        (b"-ro-bi", "-bd-bi"),
        (b"-ro-bb", "-bd-bb"),
    ];
    let bytes = css.as_bytes();

    let has_marker = bytes
        .windows(b"-ro-p".len())
        .any(|w| w.eq_ignore_ascii_case(b"-ro-p"))
        || bytes
            .windows(b"-ro-b".len())
            .any(|w| w.eq_ignore_ascii_case(b"-ro-b"));
    if !has_marker {
        return None;
    }
    rewrite_case_insensitive_aliases(css, ALIASES, |bytes, at, alias_len| {
        if bytes
            .get(at + alias_len)
            .copied()
            .is_some_and(is_name_continuation_byte)
        {
            return false;
        }
        at == 0 || {
            let prev = bytes[at - 1];
            prev.is_ascii_digit() || prev == b'.' || !is_name_continuation_byte(prev)
        }
    })
}

fn rewrite_pdfreactor_outside_sidenote_area(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }

    const FOREIGN_AT_RULE: &[u8] = b"@-ro-sidenote";
    let bytes = css.as_bytes();
    if !bytes
        .windows(FOREIGN_AT_RULE.len())
        .any(|window| window.eq_ignore_ascii_case(FOREIGN_AT_RULE))
    {
        return None;
    }

    let mut out = String::with_capacity(css.len() + 96);
    let mut cursor = 0usize;
    let mut at = 0usize;
    let mut changed = false;

    while at < bytes.len() {
        match bytes[at] {
            b'"' | b'\'' => {
                at = skip_css_string(bytes, at);
                continue;
            },
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = skip_css_comment(css, at);
                continue;
            },
            _ => {},
        }

        let matches_at_rule = bytes.len() >= at + FOREIGN_AT_RULE.len()
            && bytes[at..at + FOREIGN_AT_RULE.len()].eq_ignore_ascii_case(FOREIGN_AT_RULE)
            && is_at_keyword_boundary(bytes.get(at + FOREIGN_AT_RULE.len()).copied());
        if !matches_at_rule {
            let Some(ch) = css[at..].chars().next() else {
                break;
            };
            at += ch.len_utf8();
            continue;
        }

        let mut prelude = skip_css_whitespace_and_comments(css, at + FOREIGN_AT_RULE.len());
        if bytes.get(prelude) != Some(&b':') {
            at += FOREIGN_AT_RULE.len();
            continue;
        }
        prelude = skip_css_whitespace_and_comments(css, prelude + 1);

        const OUTSIDE: &[u8] = b"outside";
        let outside_end = prelude + OUTSIDE.len();
        let matches_outside = outside_end <= bytes.len()
            && bytes[prelude..outside_end].eq_ignore_ascii_case(OUTSIDE)
            && bytes
                .get(outside_end)
                .is_none_or(|&next| !is_name_continuation_byte(next));
        if !matches_outside {
            at += FOREIGN_AT_RULE.len();
            continue;
        }

        let open = skip_css_whitespace_and_comments(css, outside_end);
        if bytes.get(open) != Some(&b'{') {
            at += FOREIGN_AT_RULE.len();
            continue;
        }
        let Some(close) = matching_css_curly_close(css, open) else {
            at += FOREIGN_AT_RULE.len();
            continue;
        };

        let body = &css[open + 1..close];
        let inner_gaps = sidenote_inner_gap_values(body);

        out.push_str(&css[cursor..at]);
        out.push_str("@-bd-sidenote { -bd-sidenote-side: outside;");
        out.push_str(body);
        for gap in inner_gaps {
            if out.trim_end().ends_with(|c: char| c != ';' && c != '{') {
                out.push(';');
            }
            out.push_str(" -bd-sidenote-offset: ");
            out.push_str(&gap);
            out.push(';');
        }
        out.push('}');

        cursor = close + 1;
        at = close + 1;
        changed = true;
    }

    if !changed {
        return None;
    }
    out.push_str(&css[cursor..]);
    Some(out)
}

fn skip_css_comment(css: &str, at: usize) -> usize {
    css[at + 2..]
        .find("*/")
        .map_or(css.len(), |end| at + 2 + end + 2)
}

/// Prince accepts whitespace between the page type and a pseudo-class of a page selector
/// (`@page blank :left`), which css-page-3 § 4.2 forbids ("No whitespace is allowed between
/// components of a selector"); the rewrite joins them, so the rule keeps its selector.
fn rewrite_prince_page_selector_whitespace(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::Prince) {
        return None;
    }

    const PAGE: &[u8] = b"@page";
    let bytes = css.as_bytes();
    let mut out = String::new();
    let mut cursor = 0usize;
    let mut at = 0usize;
    while at < bytes.len() {
        match bytes[at] {
            b'"' | b'\'' => {
                at = skip_css_string(bytes, at);
                continue;
            },
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = skip_css_comment(css, at);
                continue;
            },
            _ => {},
        }
        let is_page = bytes.len() >= at + PAGE.len()
            && bytes[at..at + PAGE.len()].eq_ignore_ascii_case(PAGE)
            && is_at_keyword_boundary(bytes.get(at + PAGE.len()).copied());
        if !is_page {
            at += css[at..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let mut position = skip_css_whitespace_and_comments(css, at + PAGE.len());
        while position < bytes.len() && !matches!(bytes[position], b'{' | b';') {
            let name_end = position + 1;
            if bytes[position].is_ascii() && is_name_continuation_byte(bytes[position]) {
                let colon = skip_css_whitespace_and_comments(css, name_end);
                if colon > name_end && bytes.get(colon) == Some(&b':') {
                    out.push_str(&css[cursor..name_end]);
                    cursor = colon;
                }
            }
            position = name_end;
        }
        at = position;
    }
    (cursor > 0).then(|| {
        out.push_str(&css[cursor..]);
        out
    })
}

fn skip_css_whitespace_and_comments(css: &str, mut at: usize) -> usize {
    let bytes = css.as_bytes();
    loop {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        if bytes.get(at) == Some(&b'/') && bytes.get(at + 1) == Some(&b'*') {
            at = skip_css_comment(css, at);
            continue;
        }
        return at;
    }
}

fn matching_css_curly_close(css: &str, open: usize) -> Option<usize> {
    let bytes = css.as_bytes();
    let mut depth = 1usize;
    let mut at = open + 1;
    while at < bytes.len() {
        match bytes[at] {
            b'"' | b'\'' => at = skip_css_string(bytes, at),
            b'/' if bytes.get(at + 1) == Some(&b'*') => at = skip_css_comment(css, at),
            b'{' => {
                depth += 1;
                at += 1;
            },
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
                at += 1;
            },
            _ => at += 1,
        }
    }
    None
}

fn sidenote_inner_gap_values(body: &str) -> Vec<String> {
    let mut input = ParserInput::new(body);
    let mut parser = Parser::new(&mut input);
    let mut values = Vec::new();

    loop {
        parser.skip_whitespace();
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::Ident(ident) => {
                    let name = ident.as_ref().to_string();
                    if !matches!(parser.next(), Ok(Token::Colon)) {
                        super::metadata::skip_to_decl_end(&mut parser);
                        continue;
                    }
                    let value_start = parser.position().byte_index();
                    let value_end = skip_to_decl_end_byte(&mut parser);
                    if name.eq_ignore_ascii_case("margin-inline-end") {
                        let value = body[value_start..value_end].trim();
                        if !value.is_empty() {
                            values.push(value.to_string());
                        }
                    }
                },
                Token::Semicolon | Token::WhiteSpace(_) | Token::Comment(_) => {},
                _ => super::metadata::skip_to_decl_end(&mut parser),
            },
            Err(_) => return values,
        }
    }
}

fn rewrite_pdfreactor_corner_margin_box_aliases(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const ALIASES: &[(&[u8], &str)] = &[
        (b"@right-top-corner", "@top-right-corner"),
        (b"@right-bottom-corner", "@bottom-right-corner"),
        (b"@left-top-corner", "@top-left-corner"),
        (b"@left-bottom-corner", "@bottom-left-corner"),
    ];
    let bytes = css.as_bytes();

    let has_marker = bytes
        .windows("-corner".len())
        .any(|w| w.eq_ignore_ascii_case(b"-corner"));
    if !has_marker {
        return None;
    }
    rewrite_case_insensitive_aliases(css, ALIASES, |bytes, at, alias_len| {
        is_at_keyword_boundary(bytes.get(at + alias_len).copied())
    })
}

/// Prince side aliases select the middle margin box of each edge.
fn rewrite_prince_side_margin_box_aliases(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::Prince) {
        return None;
    }
    const ALIASES: &[(&[u8], &str)] = &[
        (b"@top", "@top-center"),
        (b"@bottom", "@bottom-center"),
        (b"@left", "@left-middle"),
        (b"@right", "@right-middle"),
    ];
    rewrite_case_insensitive_aliases(css, ALIASES, |bytes, at, alias_len| {
        is_at_keyword_boundary(bytes.get(at + alias_len).copied())
    })
}

fn rewrite_pdfreactor_nth_page_pseudo_alias(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }

    const ALIASES: [&[u8]; 2] = [b":-ro-nth(", b":ro-nth("];
    const REPLACEMENT: &str = ":nth(";
    let bytes = css.as_bytes();
    let matches_alias_at = |at: usize| {
        ALIASES
            .iter()
            .find(|alias| {
                bytes.len() >= at + alias.len()
                    && bytes[at..at + alias.len()].eq_ignore_ascii_case(alias)
            })
            .map(|alias| alias.len())
    };
    if !(0..bytes.len()).any(|at| matches_alias_at(at).is_some()) {
        return None;
    }
    let mut out = String::with_capacity(css.len());
    let mut i = 0;
    let mut changed = false;
    while i < bytes.len() {
        let preceding_is_colon = i > 0 && bytes[i - 1] == b':';
        if !preceding_is_colon && let Some(alias_len) = matches_alias_at(i) {
            let arg_start = i + alias_len;
            if let Some(close) = css[arg_start..].find(')') {
                let arg = css[arg_start..arg_start + close].trim();
                let mut parts = arg.split_whitespace();
                if let (Some("1"), Some(of), Some(name), None) =
                    (parts.next(), parts.next(), parts.next(), parts.next())
                    && of.eq_ignore_ascii_case("of")
                    && !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                {
                    out.push(' ');
                    out.push_str(name);
                    out.push_str(":first-of-group");
                    i = arg_start + close + 1;
                    changed = true;
                    continue;
                }
            }
            out.push_str(REPLACEMENT);
            i += alias_len;
            changed = true;
            continue;
        }
        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn rewrite_pdfreactor_last_page_pseudo_alias(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const ALIAS: &[u8] = b":-ro-last";
    const REPLACEMENT: &str = ":last";
    let bytes = css.as_bytes();
    if !bytes
        .windows(ALIAS.len())
        .any(|w| w.eq_ignore_ascii_case(ALIAS))
    {
        return None;
    }
    fn is_ident_continuation(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b >= 0x80
    }
    let mut out = String::with_capacity(css.len());
    let mut i = 0;
    let mut changed = false;
    while i < bytes.len() {
        let rest = &css[i..];
        if rest.len() >= ALIAS.len() && rest.as_bytes()[..ALIAS.len()].eq_ignore_ascii_case(ALIAS) {
            let preceding_is_colon = i > 0 && bytes[i - 1] == b':';

            let next_byte = bytes.get(i + ALIAS.len()).copied();
            let suffix_continues_ident = next_byte.is_some_and(is_ident_continuation);
            if !preceding_is_colon && !suffix_continues_ident {
                out.push_str(REPLACEMENT);
                i += ALIAS.len();
                changed = true;
                continue;
            }
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn rewrite_spot_colour_at_rules(
    css: &str,
    compat: CompatMode,
) -> (Option<String>, Vec<CompatWarning>) {
    const PRINCE: &[u8] = b"@prince-color";
    const RO_SPOT: &[u8] = b"@-ro-spot-color";
    const BD: &str = "@-bd-colour";

    let has_prince = css
        .as_bytes()
        .windows(PRINCE.len())
        .any(|w| w.eq_ignore_ascii_case(PRINCE));
    let has_ro = css
        .as_bytes()
        .windows(RO_SPOT.len())
        .any(|w| w.eq_ignore_ascii_case(RO_SPOT));
    if !has_prince && !has_ro {
        return (None, Vec::new());
    }

    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut warnings: Vec<CompatWarning> = Vec::new();
    let mut i = 0usize;
    let mut line: u32 = 1;
    let mut column: u32 = 1;
    let mut changed = false;

    while i < bytes.len() {
        let remaining = &bytes[i..];

        let matched: Option<(&[u8], CompatMode, &str)> = if remaining.len() >= RO_SPOT.len()
            && remaining[..RO_SPOT.len()].eq_ignore_ascii_case(RO_SPOT)
            && is_at_keyword_boundary(remaining.get(RO_SPOT.len()).copied())
        {
            Some((RO_SPOT, CompatMode::PdfReactor, "@-ro-spot-color"))
        } else if remaining.len() >= PRINCE.len()
            && remaining[..PRINCE.len()].eq_ignore_ascii_case(PRINCE)
            && is_at_keyword_boundary(remaining.get(PRINCE.len()).copied())
        {
            Some((PRINCE, CompatMode::Prince, "@prince-color"))
        } else {
            None
        };

        if let Some((alias_bytes, required, authored)) = matched {
            if compat == required {
                out.push_str(BD);
                changed = true;
            } else {
                out.push_str(authored);
                warnings.push(CompatWarning {
                    kind: CompatWarningKind::UnknownVendor { required },
                    property: authored.to_string(),
                    line,
                    column,
                });
            }

            i += alias_bytes.len();

            #[allow(clippy::cast_possible_truncation)]
            let alias_len = alias_bytes.len() as u32;
            column = column.saturating_add(alias_len);
            continue;
        }

        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
        if ch == '\n' {
            line = line.saturating_add(1);
            column = 1;
        } else {
            column = column.saturating_add(1);
        }
    }

    let rewritten = changed.then_some(out);
    (rewritten, warnings)
}

struct SpotColourRegistration {
    name: String,
    colour_values: String,
}

impl SpotColourRegistration {
    fn serialization(&self) -> String {
        format!(
            "@-bd-colour {} {{ colour-values: {}; }}",
            self.name, self.colour_values
        )
    }
}

enum ColourRegistrationOutput<'a> {
    Append,
    Collect(&'a mut Vec<SpotColourRegistration>),
    /// The enclosing root has already collected these generated siblings.
    SourceOnly,
}

fn rewrite_spot_colour_function_tokens(
    css: &str,
    compat: CompatMode,
    registrations: ColourRegistrationOutput<'_>,
) -> Option<String> {
    let aliases: &[(&[u8], &str)] = match compat {
        CompatMode::Prince => &[
            (b"prince-separation(", "-bd-separation("),
            (b"prince-spot(", "-bd-spot("),
        ],
        CompatMode::PdfReactor => &[
            (b"-ro-separation(", "-bd-separation("),
            (b"-ro-spot(", "-bd-spot("),
        ],
        CompatMode::None | CompatMode::Chromium | CompatMode::WeasyPrint => return None,
    };

    if !aliases.iter().any(|(needle, _)| {
        css.as_bytes()
            .windows(needle.len())
            .any(|w| w.eq_ignore_ascii_case(needle))
    }) {
        return None;
    }

    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut changed = false;

    let mut hoisted: Vec<SpotColourRegistration> = Vec::new();
    while i < bytes.len() {
        let remaining = &bytes[i..];
        let mut hit = false;
        for (needle, replacement) in aliases {
            if remaining.len() >= needle.len()
                && remaining[..needle.len()].eq_ignore_ascii_case(needle)
            {
                out.push_str(replacement);
                i += needle.len();
                if let Some(inline) = rewrite_inline_spot_arguments(&css[i..]) {
                    out.push_str(&inline.arguments);
                    i += inline.consumed;
                    if let Some(entry) = inline.registry_entry
                        && !hoisted.iter().any(|existing| existing.name == entry.name)
                    {
                        hoisted.push(entry);
                    }
                }
                changed = true;
                hit = true;
                break;
            }
        }
        if hit {
            continue;
        }
        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    if changed && !hoisted.is_empty() {
        match registrations {
            ColourRegistrationOutput::Append => {
                for registration in hoisted {
                    out.push('\n');
                    out.push_str(&registration.serialization());
                }
                out.push('\n');
            },
            ColourRegistrationOutput::Collect(output) => output.extend(hoisted),
            ColourRegistrationOutput::SourceOnly => {},
        }
    }
    changed.then_some(out)
}

struct InlineSpotArguments {
    arguments: String,

    consumed: usize,

    registry_entry: Option<SpotColourRegistration>,
}

fn rewrite_inline_spot_arguments(rest: &str) -> Option<InlineSpotArguments> {
    let bytes = rest.as_bytes();
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut splits: Vec<usize> = Vec::new();
    let mut close: Option<usize> = None;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == 92 {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
        } else {
            match b {
                b'"' | b'\'' => quote = Some(b),
                b'(' => depth += 1,
                b')' => {
                    if depth == 0 {
                        close = Some(i);
                        break;
                    }
                    depth -= 1;
                },
                b',' if depth == 0 => splits.push(i),
                _ => {},
            }
        }
        i += 1;
    }
    let close = close?;
    if splits.len() > 2 {
        return None;
    }
    let name_end = splits.first().copied().unwrap_or(close);
    let name_raw = rest[..name_end].trim();
    let quoted_name = unquote_css_string(name_raw);
    if splits.len() < 2 {
        let name = quoted_name?;
        let mut arguments = escape_css_ident(&name);
        arguments.push_str(&rest[name_end..=close]);
        return Some(InlineSpotArguments {
            arguments,
            consumed: close + 1,
            registry_entry: None,
        });
    }

    let tint_raw = rest[splits[0] + 1..splits[1]].trim();
    let alternate_raw = rest[splits[1] + 1..close].trim();
    let tint_is_number_or_percentage = tint_raw
        .strip_suffix('%')
        .unwrap_or(tint_raw)
        .parse::<f32>()
        .is_ok();
    if !tint_is_number_or_percentage || alternate_raw.is_empty() {
        return None;
    }
    let name = quoted_name.unwrap_or_else(|| name_raw.to_string());
    if name.is_empty() {
        return None;
    }
    let escaped = escape_css_ident(&name);
    Some(InlineSpotArguments {
        arguments: format!("{escaped}, {tint_raw})"),
        consumed: close + 1,
        registry_entry: Some(SpotColourRegistration {
            name: escaped,
            colour_values: alternate_raw.to_string(),
        }),
    })
}

fn unquote_css_string(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    if bytes.len() < 2 {
        return None;
    }
    let q = bytes[0];
    if (q != b'"' && q != b'\'') || bytes[bytes.len() - 1] != q {
        return None;
    }
    let inner = &s[1..s.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == char::from(92) {
            if let Some(escaped) = chars.next() {
                out.push(escaped);
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

fn escape_css_ident(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (idx, ch) in name.chars().enumerate() {
        if idx == 0 && ch.is_ascii_digit() {
            out.push(char::from(92));
            out.push('3');
            out.push(ch);
            out.push(' ');
        } else if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || (ch as u32) >= 0x80 {
            out.push(ch);
        } else {
            out.push(char::from(92));
            out.push(ch);
        }
    }
    out
}

fn rewrite_print_function_tokens(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::Prince | CompatMode::PdfReactor) {
        return None;
    }
    let mut input = ParserInput::new(css);
    let mut parser = Parser::new(&mut input);
    let mut ranges = Vec::new();
    collect_print_function_aliases(&mut parser, compat, &mut ranges);
    if ranges.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(css.len() + 7 * ranges.len());
    let mut cursor = 0;
    for (start, end, replacement) in ranges {
        out.push_str(&css[cursor..start]);
        out.push_str(replacement);
        cursor = end;
    }
    out.push_str(&css[cursor..]);
    Some(out)
}

fn collect_print_function_aliases<'i>(
    parser: &mut Parser<'i, '_>,
    compat: CompatMode,
    ranges: &mut Vec<(usize, usize, &'static str)>,
) {
    loop {
        let start = parser.position().byte_index();
        let Ok(token) = parser.next_including_whitespace_and_comments() else {
            break;
        };
        let token = token.clone();
        if let Token::Function(name) = &token {
            if compat == CompatMode::Prince && name.eq_ignore_ascii_case("leader") {
                let dotted = parser
                    .parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                        inner.expect_ident_matching("dotted")?;
                        inner.expect_exhausted()?;
                        Ok(())
                    })
                    .is_ok();
                if dotted {
                    ranges.push((start, parser.position().byte_index(), "leader('. ')"));
                }
                continue;
            }
            let replacement = if name.eq_ignore_ascii_case("cmyk") {
                Some("device-cmyk(")
            } else if compat == CompatMode::Prince && name.eq_ignore_ascii_case("prince-script") {
                Some("-bd-script(")
            } else {
                None
            };
            if let Some(replacement) = replacement {
                ranges.push((start, parser.position().byte_index(), replacement));
            }
        }
        if matches!(
            token,
            Token::Function(_)
                | Token::ParenthesisBlock
                | Token::SquareBracketBlock
                | Token::CurlyBracketBlock
        ) {
            let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                collect_print_function_aliases(inner, compat, ranges);
                Ok(())
            });
        }
    }
}

fn rewrite_pdfreactor_gray_function_tokens(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const GRAY_NEEDLE: &[u8] = b"gray(";
    const GREY_NEEDLE: &[u8] = b"grey(";

    let bytes = css.as_bytes();

    let has_any = bytes
        .windows(GRAY_NEEDLE.len())
        .any(|w| w.eq_ignore_ascii_case(GRAY_NEEDLE) || w.eq_ignore_ascii_case(GREY_NEEDLE));
    if !has_any {
        return None;
    }

    let mut out = String::with_capacity(css.len() + 32);
    let mut i = 0usize;
    let mut changed = false;

    while i < bytes.len() {
        let matches_keyword = bytes.len() >= i + GRAY_NEEDLE.len()
            && (bytes[i..i + GRAY_NEEDLE.len()].eq_ignore_ascii_case(GRAY_NEEDLE)
                || bytes[i..i + GREY_NEEDLE.len()].eq_ignore_ascii_case(GREY_NEEDLE));

        let should_rewrite =
            matches_keyword && { !(i > 0 && is_name_continuation_byte(bytes[i - 1])) };

        if should_rewrite {
            let body_start = i + GRAY_NEEDLE.len();
            let Some(close_offset) = bytes[body_start..].iter().position(|&b| b == b')') else {
                out.push_str(&css[i..body_start]);
                i = body_start;
                continue;
            };
            let body_end = body_start + close_offset;
            let body = &css[body_start..body_end];

            #[allow(clippy::redundant_closure_for_method_calls)]
            let parts: Vec<&str> = body.split(',').map(|s| s.trim()).collect();
            let level = parts.first().copied().unwrap_or("0");
            let alpha = parts.get(1).copied();

            match alpha {
                Some(alpha_token) => {
                    out.push_str("rgb(");
                    out.push_str(level);
                    out.push(' ');
                    out.push_str(level);
                    out.push(' ');
                    out.push_str(level);
                    out.push_str(" / ");
                    out.push_str(alpha_token);
                    out.push(')');
                },
                None => {
                    out.push_str("rgb(");
                    out.push_str(level);
                    out.push(' ');
                    out.push_str(level);
                    out.push(' ');
                    out.push_str(level);
                    out.push(')');
                },
            }
            i = body_end + 1;
            changed = true;
            continue;
        }

        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }

    changed.then_some(out)
}

fn legacy_attr_type_replacement(keyword: &str) -> Option<&'static str> {
    Some(match keyword.to_ascii_lowercase().as_str() {
        "string" => "raw-string",
        "integer" => "type(<integer>)",
        "length" => "type(<length>)",
        "angle" => "type(<angle>)",
        "time" => "type(<time>)",
        "frequency" => "type(<frequency>)",
        "color" => "type(<color>)",
        "url" => "type(<url>)",
        _ => return None,
    })
}

fn attr_body_end(bytes: &[u8], body_start: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = body_start;
    while i < bytes.len() {
        match bytes[i] {
            92 => i += 1,
            quote @ (b'"' | b'\'') => {
                i += 1;
                while i < bytes.len() && bytes[i] != quote {
                    i += if bytes[i] == 92 { 2 } else { 1 };
                }
            },
            b'(' => depth += 1,
            b')' if depth == 0 => return Some(i),
            b')' => depth -= 1,
            _ => {},
        }
        i += 1;
    }
    None
}

fn rewrite_legacy_attr_body(body: &str) -> Option<String> {
    let (head, tail) = match body.find(',') {
        Some(at) => (&body[..at], Some(&body[at..])),
        None => (body, None),
    };
    let mut tokens = head.split_whitespace();
    let name = tokens.next()?;
    let keyword = tokens.next()?;
    if tokens.next().is_some() {
        return None;
    }
    let replacement = legacy_attr_type_replacement(keyword)?;
    let mut out = String::with_capacity(body.len() + 12);
    out.push_str(name);
    out.push(' ');
    out.push_str(replacement);
    if let Some(tail) = tail {
        out.push_str(tail);
    }
    Some(out)
}

fn rewrite_pdfreactor_legacy_attr_types(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const NEEDLE: &[u8] = b"attr(";

    let bytes = css.as_bytes();

    if !bytes
        .windows(NEEDLE.len())
        .any(|w| w.eq_ignore_ascii_case(NEEDLE))
    {
        return None;
    }

    let mut out = String::with_capacity(css.len() + 32);
    let mut i = 0usize;
    let mut changed = false;

    while i < bytes.len() {
        let is_attr = i + NEEDLE.len() <= bytes.len()
            && bytes[i..i + NEEDLE.len()].eq_ignore_ascii_case(NEEDLE)
            && !(i > 0 && is_name_continuation_byte(bytes[i - 1]));

        if is_attr {
            let body_start = i + NEEDLE.len();
            if let Some(body_end) = attr_body_end(bytes, body_start)
                && let Some(rewritten) = rewrite_legacy_attr_body(&css[body_start..body_end])
            {
                out.push_str("attr(");
                out.push_str(&rewritten);
                out.push(')');
                i = body_end + 1;
                changed = true;
                continue;
            }

            out.push_str(&css[i..body_start]);
            i = body_start;
            continue;
        }

        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }

    changed.then_some(out)
}

/// The counter styles a vendor predefines beyond CSS Counter Styles 3: `asterisks` (PDFreactor 12.7.2 marker `* `) in
/// Prince 16.2 and PDFreactor, `-ro-footnote` in PDFreactor.
pub fn compat_builtin_counter_stylesheet_root(
    compat: CompatMode,
) -> Option<stylo_cssom_model::InternalStylesheetRoot> {
    let asterisks = || {
        stylo_cssom_model::RuleNode::counter_style(
            "asterisks",
            [
                stylo_cssom_model::RuleDeclaration::new("system", "symbolic"),
                stylo_cssom_model::RuleDeclaration::new("symbols", r#""*""#),
                stylo_cssom_model::RuleDeclaration::new("suffix", r#"" ""#),
            ],
        )
    };
    let rules = match compat {
        CompatMode::None | CompatMode::Chromium | CompatMode::WeasyPrint => return None,
        CompatMode::Prince => vec![asterisks()],
        CompatMode::PdfReactor => vec![
            asterisks(),
            stylo_cssom_model::RuleNode::counter_style(
                "-ro-footnote",
                [
                    stylo_cssom_model::RuleDeclaration::new("system", "symbolic"),
                    stylo_cssom_model::RuleDeclaration::new(
                        "symbols",
                        r#""*" "\2051 " "\2020 " "\2021 ""#,
                    ),
                    stylo_cssom_model::RuleDeclaration::new("suffix", r#"" ""#),
                ],
            ),
        ],
    };
    Some(stylo_cssom_model::InternalStylesheetRoot::new(
        stylo_cssom_model::StyleOrigin::Author,
        rules,
    ))
}

#[must_use]
pub fn project_compat_root(
    root: &stylo_cssom_model::InternalStylesheetRoot,
    compat: CompatMode,
) -> (
    stylo_cssom_model::InternalStylesheetRoot,
    Vec<CompatWarning>,
) {
    let serialization = root.projection_serialization();
    let mut registrations = Vec::new();
    let translation = translate_compat_with_registrations(
        &serialization,
        compat,
        ColourRegistrationOutput::Collect(&mut registrations),
        TranslationScope::Stylesheet,
    );
    let unchanged = translation.rewritten == serialization;
    if unchanged && registrations.is_empty() {
        return (root.clone(), translation.warnings);
    }
    let mut rules = if unchanged {
        root.rules().to_vec()
    } else {
        crate::author_rule_projection::project_rule_sources(root.rules(), &mut |css| {
            translate_compat_with_registrations(
                css,
                compat,
                ColourRegistrationOutput::SourceOnly,
                TranslationScope::Stylesheet,
            )
            .rewritten
            .into_owned()
        })
    };
    for registration in registrations {
        let css = registration.serialization();
        let generated = translate_compat(&css, compat);
        rules.extend_from_slice(
            crate::authored_rules::ParsedStylesheet::parse(&generated.rewritten).rule_nodes(),
        );
    }
    (
        stylo_cssom_model::InternalStylesheetRoot::new(root.origin(), rules),
        translation.warnings,
    )
}

#[cfg(test)]
mod prince_rewrite_tests {
    use super::{CompatMode, translate_compat, translate_compat_declarations};

    #[test]
    fn pdfreactor_rejects_unsupported_selector_rules() {
        for selector in [
            ".a:dir(ltr)",
            ".a:dir(rtl), .b",
            r".a:\64 ir(ltr)",
            ".a:/**/dir(ltr)",
            ".a:is(:dir(ltr), .a)",
            ".a:not(:dir(rtl))",
            ".a:has(h2)",
            ".a:has(> h2), .b",
            r".a:\68 as(h2)",
            ".a:/**/has(h2)",
            ".a:is(:has(h2), .a)",
            ".a:not(:has(h2))",
        ] {
            let css = format!("{selector} {{ width:200px }}");
            assert!(
                translate_compat(&css, CompatMode::PdfReactor)
                    .rewritten
                    .trim()
                    .is_empty(),
                "{selector}"
            );
            for mode in [CompatMode::None, CompatMode::Prince] {
                assert_eq!(translate_compat(&css, mode).rewritten, css);
            }
        }
        let css = r#"[data-value=":dir(ltr):has(h2)"] { content: ":dir(ltr):has(h2)"; --value: :has(h2) }"#;
        assert_eq!(translate_compat(css, CompatMode::PdfReactor).rewritten, css);
        let css = "@media print { .a:dir(ltr) { width:200px } .b { width:100px } }";
        let translated = translate_compat(css, CompatMode::PdfReactor);
        assert!(!translated.rewritten.contains("200px"));
        assert!(translated.rewritten.contains("100px"));
    }

    #[test]
    fn unchanged_compat_projection_shares_the_rule_array() {
        use stylo_cssom_model::{InternalStylesheetRoot, StyleOrigin};
        let parsed = crate::authored_rules::ParsedStylesheet::parse(
            ".a { color: red } @media print { .b { width: 10px } }",
        );
        let root = InternalStylesheetRoot::new(StyleOrigin::Author, parsed.into_rule_nodes());
        for compat in [CompatMode::None, CompatMode::Prince, CompatMode::PdfReactor] {
            let (projected, _) = super::project_compat_root(&root, compat);
            assert!(std::ptr::eq(projected.rules(), root.rules()), "{compat:?}");
        }
    }

    #[test]
    fn pdfreactor_removes_rejected_rule_nodes_from_projection() {
        use stylo_cssom_model::{InternalStylesheetRoot, StyleOrigin};
        let parsed = crate::authored_rules::ParsedStylesheet::parse(
            ".a:has(h2) { width:var(--width) } @media print { .b:dir(rtl) { width:var(--width) } .c { width:10px } }",
        );
        let root = InternalStylesheetRoot::new(StyleOrigin::Author, parsed.rule_nodes().to_vec());
        let (projected, _) = super::project_compat_root(&root, CompatMode::PdfReactor);
        assert_eq!(projected.rules().len(), 1);
        assert_eq!(projected.rules()[0].payload().nested().len(), 1);
        assert!(
            projected.rules()[0].payload().nested()[0]
                .projection_serialization()
                .contains(".c")
        );
    }

    #[test]
    fn pdfreactor_background_origin_retains_the_bleed_box() {
        use crate::declaration_parser::{
            CssomDeclarationPriority, parse_inline_style_property_declarations,
        };
        let css = "@page { background-origin: -ro-bleed-box, content-box !important }";
        assert_eq!(
            translate_compat(css, CompatMode::PdfReactor).rewritten,
            "@page { background-origin: -bd-bleed-box, content-box !important }"
        );
        for mode in [CompatMode::None, CompatMode::Prince] {
            assert_eq!(translate_compat(css, mode).rewritten, css);
        }
        assert!(
            parse_inline_style_property_declarations(
                "background-origin",
                "-bd-bleed-box, content-box",
                CssomDeclarationPriority::Normal,
                &std::sync::Arc::from("about:blank"),
                selectors::matching::QuirksMode::NoQuirks
            )
            .is_some()
        );
    }

    #[test]
    fn prince_line_height_none_retains_a_distinct_typed_value() {
        use crate::declaration_parser::{
            CssomDeclarationPriority, parse_inline_style_property_declarations,
        };
        let base = std::sync::Arc::from("about:blank");
        assert!(
            parse_inline_style_property_declarations(
                "line-height",
                "none",
                CssomDeclarationPriority::Normal,
                &base,
                selectors::matching::QuirksMode::NoQuirks
            )
            .is_none()
        );
        assert!(
            parse_inline_style_property_declarations(
                "line-height",
                "-bd-none",
                CssomDeclarationPriority::Normal,
                &base,
                selectors::matching::QuirksMode::NoQuirks
            )
            .is_some()
        );
        for value in ["none", "NoNe", "/*comment*/ none", "n\\6f ne"] {
            let css = format!("span {{ line-height: {value} !important; color: red }}");
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                "span { line-height: -bd-none !important; color: red }"
            );
            for mode in [CompatMode::None, CompatMode::PdfReactor] {
                assert_eq!(translate_compat(&css, mode).rewritten, css);
            }
        }
        assert_eq!(
            translate_compat_declarations("line-height: none", CompatMode::Prince).rewritten,
            "line-height: -bd-none"
        );
        for value in ["normal", "0", "none extra", "var(--height)"] {
            let css = format!("span {{ line-height: {value} }}");
            assert_eq!(translate_compat(&css, CompatMode::Prince).rewritten, css);
        }
    }

    #[test]
    fn script_content_functions_require_prince_compatibility() {
        let css = r#"p::before { content: prince-script(label, counter(item)) ':'; --text: "prince-script("; /* prince-script( */ }"#;
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            css.replace("content: prince-script(", "content: -bd-script(")
        );
        for mode in [CompatMode::None, CompatMode::PdfReactor] {
            assert_eq!(translate_compat(css, mode).rewritten, css);
        }
    }

    #[test]
    fn chromium_does_not_enable_print_vendor_syntax() {
        let css = "@supports(prince-hyphens:auto){p{prince-hyphens:auto;color:cmyk(0,0,0,1);-ro-line-height:2}}";
        assert_eq!(translate_compat(css, CompatMode::Chromium).rewritten, css);
        assert!(super::compat_builtin_counter_stylesheet_root(CompatMode::Chromium).is_none());
    }

    #[test]
    fn prince_dotted_leaders_use_a_spaced_dot_pattern() {
        for function in [
            "leader(dotted)",
            "LEADER(DoTtEd)",
            r"leader(\64 otted)",
            "leader(/*a*/ dotted /*b*/)",
        ] {
            let declarations = format!("content: {function} '9'");
            let expected = "content: leader('. ') '9'";
            assert_eq!(
                translate_compat_declarations(&declarations, CompatMode::Prince).rewritten,
                expected
            );
            let css = format!(
                "@page{{@bottom-left{{{declarations}}}}}p{{--fill:var(--x,{function});content:var(--fill)}}"
            );
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                css.replace(function, "leader('. ')")
            );
            for mode in [
                CompatMode::None,
                CompatMode::Chromium,
                CompatMode::PdfReactor,
                CompatMode::WeasyPrint,
            ] {
                assert_eq!(translate_compat(&css, mode).rewritten, css);
                assert_eq!(
                    translate_compat_declarations(&declarations, mode).rewritten,
                    declarations
                );
            }
        }
        let css = r#"p{content: "leader(dotted)" leader('.') leader(solid) leader(space);--invalid:leader(dotted extra)}"#;
        assert_eq!(translate_compat(css, CompatMode::Prince).rewritten, css);
    }

    #[test]
    fn cmyk_alias_requires_print_compatibility_and_function_tokens() {
        let css = r#"a { color: red; color: cmyk(0.8,0.5,0,0.3); content: "cmyk("; /* cmyk( */ background: device-cmyk(0,0,0,1); --other: not-cmyk(1); --nested: outer(CMYK(0,0,0,1)) }"#;
        let expected = css
            .replace("color: cmyk(", "color: device-cmyk(")
            .replace("outer(CMYK(", "outer(device-cmyk(");
        for mode in [CompatMode::Prince, CompatMode::PdfReactor] {
            assert_eq!(translate_compat(css, mode).rewritten, expected);
            assert_eq!(
                translate_compat_declarations("color:cmyk(0.8,0.5,0,0.3)", mode).rewritten,
                "color:device-cmyk(0.8,0.5,0,0.3)"
            );
        }
        for mode in [CompatMode::None, CompatMode::WeasyPrint] {
            assert_eq!(translate_compat(css, mode).rewritten, css);
        }
    }

    #[test]
    fn prince_hyphens_aliases_require_prince_compatibility() {
        for property in ["prince-hyphens", "-prince-hyphens"] {
            let css = format!("p {{ {property}: auto }}");
            let translated = translate_compat(&css, CompatMode::Prince);
            assert!(translated.rewritten.contains("hyphens: auto;"));
            for mode in [CompatMode::None, CompatMode::PdfReactor] {
                assert_eq!(translate_compat(&css, mode).rewritten, css);
            }
        }
    }

    #[test]
    fn prince_line_stacking_aliases_require_prince_compatibility() {
        for property in [
            "line-stacking-strategy",
            "prince-line-stacking-strategy",
            "-prince-line-stacking-strategy",
        ] {
            let css = format!("p {{ {property}: block-line-height }}");
            assert!(
                translate_compat(&css, CompatMode::Prince)
                    .rewritten
                    .contains("-bd-line-stacking-strategy: block-line-height;")
            );
            for mode in [CompatMode::None, CompatMode::PdfReactor] {
                assert_eq!(translate_compat(&css, mode).rewritten, css);
            }
        }
    }

    #[test]
    fn prince_inside_margin_alias_preserves_its_length() {
        for property in ["margin-inside", "-prince-margin-inside", "MaRgIn-InSiDe"] {
            let declarations = format!("{property}:19mm!important");
            let expected = "-bd-margin-inside:19mm!important";
            assert_eq!(
                translate_compat_declarations(&declarations, CompatMode::Prince).rewritten,
                expected
            );
            let css = format!("@page{{{declarations}}}");
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                format!("@page{{{expected}}}")
            );
            for mode in [CompatMode::None, CompatMode::PdfReactor] {
                assert_eq!(translate_compat(&css, mode).rewritten, css);
                assert_eq!(
                    translate_compat_declarations(&declarations, mode).rewritten,
                    declarations
                );
            }
        }
    }

    #[test]
    fn prince_outside_margin_reaches_a_style_declaration() {
        let css = "h1 { margin-outside: -60mm }";
        let translated = translate_compat(css, CompatMode::Prince);
        assert_eq!(translated.rewritten, "h1 { -bd-margin-outside: -60mm }");
        let parsed = crate::authored_rules::ParsedStylesheet::parse(&translated.rewritten);
        assert_eq!(
            parsed.rule_nodes()[0]
                .payload()
                .declaration_block()
                .unwrap()
                .declarations()
                .len(),
            1
        );
        for mode in [CompatMode::None, CompatMode::PdfReactor] {
            assert_eq!(translate_compat(css, mode).rewritten, css);
        }
        let ordered = "h1 { margin-outside:-10pt!important; margin:0 30pt }";
        assert_eq!(
            translate_compat(ordered, CompatMode::Prince).rewritten,
            "h1 { -bd-margin-outside:-10pt!important; margin:0 30pt }"
        );
    }

    #[test]
    fn prince_ignores_margin_break_before_the_cascade() {
        for value in ["auto", "keep", "discard", "var(--margin)"] {
            let declarations = format!("color:red; MaRgIn-BrEaK:{value};");
            assert_eq!(
                translate_compat_declarations(&declarations, CompatMode::Prince).rewritten,
                "color:red; "
            );
            let css = format!("p {{ {declarations} }}");
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                "p { color:red; }"
            );
            for compat in [
                CompatMode::None,
                CompatMode::PdfReactor,
                CompatMode::WeasyPrint,
                CompatMode::Chromium,
            ] {
                assert_eq!(translate_compat(&css, compat).rewritten, css);
            }
        }
        let css = "@supports (margin-break:discard) { p { color:red } }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
        );
    }

    #[test]
    fn prince_ignores_webkit_background_size() {
        let css = "@page { background-size:50%; -webkit-background-size:100%; color:red }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@page { background-size:50%; color:red }"
        );
        for mode in [CompatMode::None, CompatMode::PdfReactor] {
            assert_eq!(translate_compat(css, mode).rewritten, css);
        }
    }

    #[test]
    fn prince_line_height_quirk_is_explicit_and_mode_scoped() {
        let css = "@prince-quirks line-height-12; p { line-height: normal }";
        let parsed = crate::authored_rules::ParsedStylesheet::parse(css);
        let root = stylo_cssom_model::InternalStylesheetRoot::new(
            stylo_cssom_model::StyleOrigin::Author,
            parsed.rule_nodes(),
        );
        let (projected, _) = super::project_compat_root(&root, CompatMode::Prince);
        assert_eq!(
            projected.rules()[0].grammar(),
            stylo_cssom_model::RuleGrammar::Style
        );
        assert_eq!(
            projected.rules()[0]
                .payload()
                .declaration_block()
                .unwrap()
                .declarations()
                .len(),
            1
        );
        assert_eq!(
            root.rules()[0].grammar(),
            stylo_cssom_model::RuleGrammar::Unknown
        );
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            ":root { -bd-line-height-quirk: one-point-two } p { line-height: normal }"
        );
        for mode in [CompatMode::None, CompatMode::PdfReactor] {
            assert_eq!(translate_compat(css, mode).rewritten, css);
        }
        let invalid = "@prince-quirks line-height-12 extra; p { color: red }";
        assert_eq!(
            translate_compat(invalid, CompatMode::Prince).rewritten,
            invalid
        );
    }

    #[test]
    fn prince_joins_a_page_type_and_its_pseudo_class() {
        let css = "@page blank :left { @top-left { content: normal } } @page :right { margin: 0 }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@page blank:left { @top-left { content: normal } } @page :right { margin: 0 }"
        );
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    /// Prince's legacy display footnote uses the page area, independent of float-reference.
    #[test]
    fn prince_takes_a_prince_footnote_display_as_a_footnote_float() {
        let css = ".fn { display: none; display: prince-footnote; margin: 0 }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            ".fn { display: none; display: block; float: -bd-prince-page-footnote; margin: 0 }"
        );
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    /// Prince 16.2 takes the `contents` keyword of the 2006 css3-gcpm draft as `content()`; the name of a string is
    /// never a keyword.
    #[test]
    fn prince_takes_the_string_set_contents_keyword_as_the_element_text() {
        let css = "h2 { string-set: title contents, contents '<' contents }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "h2 { string-set: title content(text), contents '<' content(text) }"
        );
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    /// PDFreactor 12.7.2 takes `self`, `before`, `after` and `first-letter` as `content()` sources; the name of a
    /// string is never a keyword.
    #[test]
    fn pdfreactor_takes_the_string_set_keywords_as_content_sources() {
        let css =
            "h2 { string-set: before self, after before counter(c, upper-roman) first-letter }";
        assert_eq!(
            translate_compat(css, CompatMode::PdfReactor).rewritten,
            "h2 { string-set: before content(text), after content(before) counter(c, upper-roman) \
             content(first-letter) }"
        );
        assert_eq!(translate_compat(css, CompatMode::Prince).rewritten, css);
    }

    /// Prince's `flow: static(<name>)` takes the element out of the normal flow into a named flow that a margin box shows
    /// with `content: flow(<name>)`: a running element.
    #[test]
    fn prince_static_flows_are_running_elements() {
        for property in ["flow", "-prince-flow"] {
            for value in ["static(head)", "static(head, start)"] {
                let css = format!(".h {{ {property}: {value} }}");
                assert_eq!(
                    translate_compat(&css, CompatMode::Prince).rewritten,
                    format!(".h {{ {property}: {value} ; position: running(head);}}")
                );
            }
        }
        assert_eq!(
            translate_compat(
                "@page { @top-left { content: flow(head) } }",
                CompatMode::Prince
            )
            .rewritten,
            "@page { @top-left { content: element(head) } }"
        );
        let css = "@page { @top-left { content: flow(head) } } .h { flow: static(head) }";
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    /// Prince 16.2 has no `inline` float reference: its initial `column` makes `top`, `bottom` and `top-bottom`
    /// column floats, which the native keywords keep for the initial reference.
    #[test]
    fn prince_takes_top_and_bottom_floats_as_column_floats() {
        for (value, native) in [
            ("top", "-bd-prince-top"),
            ("bottom", "-bd-prince-bottom"),
            ("top-bottom", "-bd-prince-top-unless-room"),
        ] {
            let css = format!(".f {{ float: {value} }}");
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                format!(".f {{ float: {value} ; float: {native};}}")
            );
            assert_eq!(translate_compat(&css, CompatMode::None).rewritten, css);
        }
    }

    /// A `style` attribute takes the translation of a declaration block: Prince 16.2 and PDFreactor 12.7.2 read
    /// their extensions there too.
    #[test]
    fn prince_opentype_preserves_declaration_order_and_priority() {
        let css = "font-variant: prince-opentype(dlig, onum) !important; font-variant: normal";
        assert_eq!(
            translate_compat_declarations(css, CompatMode::Prince).rewritten,
            "font-variant: normal !important; -bd-font-variant-features: \"liga\" 0, \"clig\" 0, \"calt\" 0, \"dlig\" 1, \"onum\" 1 !important; font-variant: normal"
        );
        for mode in [CompatMode::None, CompatMode::PdfReactor] {
            assert_eq!(translate_compat_declarations(css, mode).rewritten, css);
        }
        let css = "p { font-variant: PRINCE-OPENTYPE(aalt(2), ss013, liga0) }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "p { font-variant: normal; -bd-font-variant-features: \"liga\" 0, \"clig\" 0, \"calt\" 0, \"aalt\" 2, \"ss01\" 3, \"liga\" 0}"
        );
        for value in ["", "liga,", "abc", "liga(-1)", "liga(1.5)", "liga junk"] {
            let css = format!("p {{ font-variant: prince-opentype({value}) }}");
            assert_eq!(translate_compat(&css, CompatMode::Prince).rewritten, css);
        }
    }

    #[test]
    fn prince_opentype_is_reset_by_font_shorthands() {
        use style::properties::{PropertyId, declaration_block::parse_style_attribute};
        use style::stylesheets::{CssRuleType, UrlExtraData};

        let url: UrlExtraData = url::Url::parse("https://example.test/style.css")
            .unwrap()
            .into();
        let property =
            PropertyId::parse_enabled_for_all_content("-bd-font-variant-features").unwrap();
        for (css, expected) in [
            (
                "font-variant:prince-opentype(liga);font-variant:normal",
                "normal",
            ),
            (
                "font-variant:prince-opentype(liga);font:20px serif",
                "normal",
            ),
            (
                "font-variant:prince-opentype(liga)!important;font-variant:normal",
                "\"liga\" 0, \"clig\" 0, \"calt\" 0, \"liga\"",
            ),
            (
                "font-feature-settings:\"liga\";font-variant:prince-opentype(dlig)",
                "\"liga\" 0, \"clig\" 0, \"calt\" 0, \"dlig\"",
            ),
        ] {
            let translated = translate_compat_declarations(css, CompatMode::Prince);
            let block = parse_style_attribute(
                &translated.rewritten,
                &url,
                None,
                selectors::matching::QuirksMode::NoQuirks,
                CssRuleType::Style,
            );
            let mut value = String::new();
            block.property_value_to_css(&property, &mut value).unwrap();
            assert_eq!(value, expected, "{css}");
        }
    }

    #[test]
    fn a_declaration_list_takes_the_translation_of_a_declaration_block() {
        for (css, translated) in [
            ("float: top", "float: top; float: -bd-prince-top;"),
            (
                "display: prince-footnote; margin: 0",
                "display: block; float: -bd-prince-page-footnote; margin: 0",
            ),
        ] {
            assert_eq!(
                translate_compat_declarations(css, CompatMode::Prince).rewritten,
                translated
            );
            assert!(translate_compat_declarations(css, CompatMode::None).is_borrowed());
        }
    }

    /// Prince 16.2 lays out `inline-footnote` exactly as `float: footnote; footnote-display: inline`.
    #[test]
    fn prince_takes_an_inline_footnote_float_as_an_inline_footnote() {
        for property in ["float", "-prince-float", "-prince-float-placement"] {
            let css = format!(".fn {{ {property}: inline-footnote }}");
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                format!(
                    ".fn {{ {property}: inline-footnote ; float: footnote; footnote-display: inline;}}"
                ),
                "{property}"
            );
        }
    }

    /// Prince 16.2 also names the footnote area `@footnotes`.
    #[test]
    fn prince_takes_footnotes_as_the_footnote_area() {
        let css = "@page { @footnotes { border-top: thin solid; width: 35vw } }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@page { @footnote { border-top: thin solid; width: 35-bd-aw } }"
        );
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    /// Prince 16.2 and PDFreactor 12.7.2 ignore the unprefixed css-gcpm-3 `footnote-policy`; Prince takes its own
    /// `-prince-footnote-policy`.
    #[test]
    fn prince_resolves_page_viewport_units_against_the_page_area() {
        let css =
            "@page { margin: 10vw; @footnote { width: calc(35vw - 1vmin) } } p { width: 10vw }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@page { margin: 10-bd-aw; @footnote { width: calc(35-bd-aw - 1-bd-amin) } } p { width: 10vw }"
        );
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    #[test]
    fn prince_takes_a_footnote_border_clip_length_as_its_rule_length() {
        let css = "@page { @footnote { border-top: thin solid; border-clip: 3em } } p { border-clip: 3em }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@page { @footnote { border-top: thin solid; -bd-footnote-rule-length: 3em } } p { border-clip: 3em }"
        );
        for kept in [
            "@page { @footnote { border-clip: 25% } }",
            "@page { @footnote { border-clip: 10pt 1fr 10pt } }",
        ] {
            assert_eq!(translate_compat(kept, CompatMode::Prince).rewritten, kept);
        }
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    #[test]
    fn prince_keeps_the_logical_viewport_units_it_does_not_know_in_page() {
        let css = "@page { margin: 10vi 10vb }";
        assert_eq!(translate_compat(css, CompatMode::Prince).rewritten, css);
    }

    /// Prince 16.2 takes `symbols()` with strings separated by commas as a fixed system from 1 and drops a
    /// declaration with the standard form.
    #[test]
    fn prince_takes_comma_separated_symbols_as_a_fixed_system() {
        let prince = |css: &str| {
            translate_compat(css, CompatMode::Prince)
                .rewritten
                .into_owned()
        };
        assert_eq!(
            prince("p::before { content: counter(c, symbols('*', '\\2020')) \"|\" }"),
            "p::before { content: counter(c, symbols(fixed '*' '\\2020')) \"|\" }"
        );
        assert_eq!(
            prince("ol { list-style-type: symbols(\"x\", \"y\"); margin: 0 }"),
            "ol { list-style-type: symbols(fixed \"x\" \"y\"); margin: 0 }"
        );
        for dropped in [
            "symbols(symbolic '*' '+')",
            "symbols('*' '+')",
            "symbols(fixed '*')",
        ] {
            assert_eq!(
                prince(&format!(
                    "p::before {{ content: counter(c, {dropped}); margin: 0 }}"
                )),
                "p::before { margin: 0 }"
            );
        }
        let css = "p::before { content: counter(c, symbols('*', '+')) }";
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }

    #[test]
    fn prince_drops_the_list_style_types_it_does_not_support() {
        let prince = |css: &str| {
            translate_compat(css, CompatMode::Prince)
                .rewritten
                .into_owned()
        };
        for kept in [
            "ol { list-style-type: lower-roman }",
            "ul { list-style: square inside }",
            "ol { list-style-type: japanese-informal }",
            "ol { list-style-type: asterisks }",
            "ol { list-style-type: var(--type) }",
            "ul { list-style: inside url(\"a b.png\") }",
        ] {
            assert_eq!(prince(kept), kept);
        }
        assert_eq!(
            prince("ol { list-style-type: hebrew; margin: 0 }"),
            "ol { margin: 0 }"
        );
        assert_eq!(prince("ul { list-style: hebrew inside }"), "ul { }");
        assert_eq!(prince("ul { list-style-type: \"-\" }"), "ul { }");
        assert_eq!(
            prince("ul { list-style-type: symbols(cyclic \"*\") }"),
            "ul { }"
        );
        assert_eq!(
            prince("@counter-style x { system: cyclic; symbols: '*' } ol { margin: 0 }"),
            " ol { margin: 0 }"
        );
        let css = "@counter-style x { system: cyclic } ol { list-style-type: hebrew }";
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
        assert_eq!(translate_compat(css, CompatMode::PdfReactor).rewritten, css);
    }

    #[test]
    fn pdfreactor_rejects_aspect_ratio_declarations_and_supports_probes() {
        for name in ["aspect-ratio", "ASPECT-RATIO", r"aspect\2d ratio"] {
            for value in ["2", "21/9", "auto 2", "var(--ratio)", "2 !important"] {
                let declarations = format!("width:210px; {name}:{value};");
                assert_eq!(
                    translate_compat_declarations(&declarations, CompatMode::PdfReactor).rewritten,
                    "width:210px; "
                );
                let css = format!("p {{ {declarations} }}");
                assert_eq!(
                    translate_compat(&css, CompatMode::PdfReactor).rewritten,
                    "p { width:210px; }"
                );
                for compat in [CompatMode::None, CompatMode::Prince] {
                    assert_eq!(translate_compat(&css, compat).rewritten, css);
                }
            }
        }
        let css = "@supports (aspect-ratio: 2) { p { width:210px } }";
        assert_eq!(
            translate_compat(css, CompatMode::PdfReactor).rewritten,
            "@supports (not (--bd-compat-satisfied: 1)) { p { width:210px } }"
        );
        for compat in [CompatMode::None, CompatMode::Prince] {
            assert_eq!(translate_compat(css, compat).rewritten, css);
        }
        let custom = "p { --aspect-ratio:2; width:210px }";
        assert_eq!(
            translate_compat(custom, CompatMode::PdfReactor).rewritten,
            custom
        );
    }

    #[test]
    fn pdfreactor_drops_inset_shorthand_without_dropping_its_longhands() {
        for name in ["inset", "INSET", r"in\73 et"] {
            for value in ["0", "initial", "var(--offset)", "0 !important"] {
                let declarations = format!("top:15px; left:30px; {name}:{value};");
                assert_eq!(
                    translate_compat_declarations(&declarations, CompatMode::PdfReactor).rewritten,
                    "top:15px; left:30px; "
                );
                let css = format!("p {{ {declarations} }}");
                assert_eq!(
                    translate_compat(&css, CompatMode::PdfReactor).rewritten,
                    "p { top:15px; left:30px; }"
                );
                for compat in [CompatMode::None, CompatMode::Prince] {
                    assert_eq!(translate_compat(&css, compat).rewritten, css);
                }
            }
        }
        let css = "p { --inset:0; top:0; right:0; bottom:0; left:0; inset-block:0; inset-inline:0; inset-block-start:0; inset-inline-end:0 }";
        assert_eq!(translate_compat(css, CompatMode::PdfReactor).rewritten, css);
    }

    #[test]
    fn chromium_rejects_intrinsic_auto_repetition_before_the_cascade() {
        for property in [
            "grid-template-rows",
            "grid-template-columns",
            "grid-template",
            "grid",
        ] {
            for repeat in [
                "repeat(auto-fill,[row] auto)",
                "repeat(auto-fit,min-content)",
            ] {
                let value = if property.ends_with("rows") || property.ends_with("columns") {
                    repeat.to_owned()
                } else {
                    format!("{repeat} / 30px")
                };
                let css = format!("p {{ {property}:10px 20px; {property}:{value}; }}");
                assert_eq!(
                    translate_compat(&css, CompatMode::Chromium).rewritten,
                    format!("p {{ {property}:10px 20px; }}")
                );
                for compat in [CompatMode::None, CompatMode::Prince, CompatMode::PdfReactor] {
                    assert_eq!(translate_compat(&css, compat).rewritten, css);
                }
            }
        }
        for value in ["repeat(auto-fill,20px)", "var(--tracks)"] {
            let css = format!("p {{ grid-template-rows:{value}; }}");
            assert_eq!(translate_compat(&css, CompatMode::Chromium).rewritten, css);
        }
        let css = "@supports (grid-template-rows:repeat(auto-fill,auto)) { p { color:red } }";
        assert_eq!(
            translate_compat(css, CompatMode::Chromium).rewritten,
            "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
        );
    }

    #[test]
    fn prince_rejects_unprefixed_text_wrap_before_the_cascade() {
        for property in ["text-wrap", "text-wrap-mode", "text-wrap-style"] {
            for value in [
                "wrap",
                "nowrap",
                "balance",
                "auto",
                "var(--wrap)",
                "inherit",
            ] {
                let declarations = format!("color:red; {property}:{value};");
                assert_eq!(
                    translate_compat_declarations(&declarations, CompatMode::Prince).rewritten,
                    "color:red; "
                );
                let css = format!("p {{ {declarations} }}");
                assert_eq!(
                    translate_compat(&css, CompatMode::Prince).rewritten,
                    "p { color:red; }"
                );
                assert_eq!(translate_compat(&css, CompatMode::None).rewritten, css);
            }
            let css = format!("@supports ({property}:balance) {{ p {{ color:red }} }}");
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
            );
        }
    }

    #[test]
    fn prince_hyphenation_minimums_have_independent_native_properties() {
        let source = "-prince-hyphenate-before:3;-prince-hyphenate-after:4;";
        let translated = translate_compat_declarations(source, CompatMode::Prince);
        assert_eq!(
            translated.rewritten.split_whitespace().collect::<String>(),
            format!("{source}hyphenate-before:3;hyphenate-after:4;")
        );
        for property in [
            "hyphenate-before",
            "hyphenate-after",
            "-prince-hyphenate-before",
            "-prince-hyphenate-after",
        ] {
            for minimum in [0, 1] {
                let source = format!("color:red;{property}:{minimum};");
                assert_eq!(
                    translate_compat_declarations(&source, CompatMode::Prince).rewritten,
                    "color:red;"
                );
                let query = format!("@supports ({property}:{minimum}) {{ p {{ color:red }} }}");
                assert_eq!(
                    translate_compat(&query, CompatMode::Prince).rewritten,
                    "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
                );
            }
        }
    }

    #[test]
    fn prince_rejects_unsupported_hyphenate_limit_chars() {
        for value in ["4", "20", "auto", "4 3 3", "var(--minimum)"] {
            let source = format!("p {{ color:red; hyphenate-limit-chars:{value}; }}");
            assert_eq!(
                translate_compat(&source, CompatMode::Prince).rewritten,
                "p { color:red; }"
            );
            assert_eq!(
                translate_compat(&source, CompatMode::None).rewritten,
                source
            );
        }
    }

    #[test]
    fn unsupported_hanging_punctuation_is_rejected_before_the_cascade() {
        for (compat, value) in [CompatMode::PdfReactor, CompatMode::Prince]
            .into_iter()
            .flat_map(|compat| {
                [
                    "none",
                    "first",
                    "last",
                    "first last",
                    "allow-end",
                    "force-end",
                    "var(--hang)",
                ]
                .map(|value| (compat, value))
            })
        {
            let declarations = format!("color:red; HaNgInG-PuNcTuAtIoN:{value};");
            assert_eq!(
                translate_compat_declarations(&declarations, compat).rewritten,
                "color:red; "
            );
            let css = format!("p {{ {declarations} }}");
            assert_eq!(translate_compat(&css, compat).rewritten, "p { color:red; }");
            for compat in [
                CompatMode::None,
                CompatMode::WeasyPrint,
                CompatMode::Chromium,
            ] {
                assert_eq!(translate_compat(&css, compat).rewritten, css);
            }
        }
        let css = "@supports (hanging-punctuation:first) { p { color:red } }";
        for compat in [CompatMode::PdfReactor, CompatMode::Prince] {
            assert_eq!(
                translate_compat(css, compat).rewritten,
                "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
            );
        }
    }

    #[test]
    fn pdfreactor_rejects_wavy_decoration_before_the_cascade() {
        for decoration in [
            "solid", "double", "dotted", "dashed", "wavy", "WAVY", "w\\61vy",
        ] {
            let unsupported = matches!(decoration, "wavy" | "WAVY" | "w\\61vy");
            for (property, value) in [
                ("text-decoration-style", decoration.to_owned()),
                ("text-decoration", format!("red {decoration} underline")),
            ] {
                let css = format!("@supports ({property}:{value}) {{ p {{ color:red }} }}");
                let expected = if unsupported {
                    "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
                } else {
                    &css
                };
                assert_eq!(
                    translate_compat(&css, CompatMode::PdfReactor).rewritten,
                    expected
                );
                let declarations = format!("color:red; {property}:{value}");
                let translated =
                    translate_compat_declarations(&declarations, CompatMode::PdfReactor);
                assert!(translated.rewritten.contains("color:red"));
                assert_eq!(translated.rewritten.contains(property), !unsupported);
                for compat in [
                    CompatMode::None,
                    CompatMode::Prince,
                    CompatMode::WeasyPrint,
                    CompatMode::Chromium,
                ] {
                    assert_eq!(translate_compat(&css, compat).rewritten, css);
                    assert_eq!(
                        translate_compat_declarations(&declarations, compat).rewritten,
                        declarations
                    );
                }
            }
        }
    }

    #[test]
    fn pdfreactor_rejects_ruby_display_types_before_the_cascade() {
        for display in [
            "ruby",
            "ruby-base",
            "ruby-text",
            "ruby-base-container",
            "ruby-text-container",
            "block ruby",
            "RUBY",
            r"r\75 by",
        ] {
            let declarations = format!("display:inline;display:{display}");
            let css = format!("@supports (display:{display}) {{ p {{ color:red }} }}");
            assert_eq!(
                translate_compat_declarations(&declarations, CompatMode::PdfReactor)
                    .rewritten
                    .matches("display:")
                    .count(),
                1,
                "{display}",
            );
            assert_eq!(
                translate_compat(&css, CompatMode::PdfReactor).rewritten,
                "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }",
            );
            for compat in [
                CompatMode::None,
                CompatMode::Prince,
                CompatMode::WeasyPrint,
                CompatMode::Chromium,
            ] {
                assert_eq!(
                    translate_compat_declarations(&declarations, compat).rewritten,
                    declarations
                );
                assert_eq!(translate_compat(&css, compat).rewritten, css);
            }
        }
        let declarations = "display:inline;display:inline-flex";
        assert_eq!(
            translate_compat_declarations(declarations, CompatMode::PdfReactor).rewritten,
            declarations
        );
    }

    #[test]
    fn pdfreactor_rejects_unsupported_caps_before_the_cascade() {
        for declaration in ["font-variant-caps:normal", "font-variant:all-small-caps"] {
            let declarations = format!("font-variant:small-caps; {declaration}; color:red");
            assert_eq!(
                translate_compat_declarations(&declarations, CompatMode::PdfReactor).rewritten,
                "font-variant:small-caps; color:red"
            );
            let css = format!("p {{ {declarations} }}");
            assert_eq!(
                translate_compat(&css, CompatMode::PdfReactor).rewritten,
                "p { font-variant:small-caps; color:red }"
            );
            for compat in [
                CompatMode::None,
                CompatMode::Prince,
                CompatMode::WeasyPrint,
                CompatMode::Chromium,
            ] {
                assert_eq!(translate_compat(&css, compat).rewritten, css);
            }
        }
        for condition in [
            "font-variant-caps:small-caps",
            "font-variant:all-small-caps",
        ] {
            let css = format!("@supports ({condition}) {{ p {{ color:red }} }}");
            assert_eq!(
                translate_compat(&css, CompatMode::PdfReactor).rewritten,
                "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
            );
        }
    }

    #[test]
    fn print_profiles_reject_block_flow_root_before_the_cascade() {
        for value in [
            "flow-root",
            "block flow-root",
            "flow-root list-item",
            r"fl\6f w-root",
        ] {
            let css = format!("p {{ display:inline-block; display:{value}; }}");
            for compat in [CompatMode::PdfReactor, CompatMode::Prince] {
                assert_eq!(
                    translate_compat(&css, compat).rewritten,
                    "p { display:inline-block; }"
                );
                let supports = format!("@supports (display:{value}) {{ p {{ color:red }} }}");
                assert_eq!(
                    translate_compat(&supports, compat).rewritten,
                    "@supports (not (--bd-compat-satisfied: 1)) { p { color:red } }"
                );
            }
            for compat in [
                CompatMode::None,
                CompatMode::Chromium,
                CompatMode::WeasyPrint,
            ] {
                assert_eq!(translate_compat(&css, compat).rewritten, css);
            }
        }
        let css = "p { display:inline-block; --display:flow-root; display:var(--display) }";
        for compat in [CompatMode::PdfReactor, CompatMode::Prince] {
            assert_eq!(translate_compat(css, compat).rewritten, css);
        }
    }

    #[test]
    fn pdfreactor_rejects_subgrid_before_the_cascade() {
        for property in [
            "grid-template-rows",
            "grid-template-columns",
            "grid-template",
            "grid",
        ] {
            let value = if property.ends_with("rows") || property.ends_with("columns") {
                "subgrid [edge]"
            } else {
                "subgrid / 20px"
            };
            let css = format!("p {{ {property}:30px 80px; {property}:{value}; }}");
            assert_eq!(
                translate_compat(&css, CompatMode::PdfReactor).rewritten,
                format!("p {{ {property}:30px 80px; }}")
            );
            for compat in [CompatMode::None, CompatMode::Prince] {
                assert_eq!(translate_compat(&css, compat).rewritten, css);
            }
        }
        let css = "p { --tracks:subgrid; grid-template-rows:var(--tracks) }";
        assert_eq!(translate_compat(css, CompatMode::PdfReactor).rewritten, css);
    }

    #[test]
    fn pdfreactor_comparison_functions_keep_declaration_and_variable_fallbacks() {
        for value in [
            "clamp(30px,40px,50px)",
            "min(30px,40px)",
            "max(30px,40px)",
            r"cl\61mp(30px,40px,50px)",
            "clamp(30px,var(--size),50px)",
        ] {
            let css = format!("p {{ font-size:20px; font-size:{value}; }}");
            assert_eq!(
                translate_compat(&css, CompatMode::PdfReactor).rewritten,
                "p { font-size:20px; }"
            );
            for compat in [CompatMode::None, CompatMode::Prince] {
                assert_eq!(translate_compat(&css, compat).rewritten, css);
            }
        }
        for css in [
            "p { --size:clamp(30px,40px,50px); font-size:var(--size) }",
            "p { font-size:var(--size,clamp(30px,40px,50px)) }",
            "p { font-size:calc(10px + var(--size,min(20px,30px))) }",
            "p { content:'clamp(30px,40px,50px)' }",
            "p { font-size:garbage calc(10px + min(20px,30px)) }",
        ] {
            assert_eq!(translate_compat(css, CompatMode::PdfReactor).rewritten, css);
        }
        for priority in ["", " !important"] {
            let css =
                format!("p {{ font-size:20px; font-size:calc(10px + min(20px,30px)){priority}; }}");
            assert_eq!(
                translate_compat(&css, CompatMode::PdfReactor).rewritten,
                format!("p {{ font-size:20px; font-size: unset{priority}; }}")
            );
        }
    }

    #[test]
    fn prince_and_pdfreactor_ignore_an_unprefixed_footnote_policy() {
        let css = "p { footnote-policy: line; margin: 0 }";
        for compat in [CompatMode::Prince, CompatMode::PdfReactor] {
            assert_eq!(
                translate_compat(css, compat).rewritten,
                "p { margin: 0 }",
                "{compat:?}"
            );
        }
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
        assert_eq!(
            translate_compat(
                "p { -prince-footnote-policy: keep-with-line }",
                CompatMode::Prince
            )
            .rewritten,
            "p { -prince-footnote-policy: keep-with-line ; footnote-policy: line;}"
        );
    }

    /// A `<link media=print>` sheet projects its rules inside a media rule without source text; its compat projection
    /// must see the source of its rules.
    #[test]
    fn prince_rewrites_the_rules_of_a_sheet_with_a_media_list() {
        let rules =
            crate::authored_rules::ParsedStylesheet::parse(".fn { display: prince-footnote }")
                .rule_nodes()
                .to_vec();
        let root = stylo_cssom_model::InternalStylesheetRoot::new(
            stylo_cssom_model::StyleOrigin::Author,
            vec![stylo_cssom_model::RuleNode::media("print", rules)],
        );
        let (projected, _) = super::project_compat_root(&root, CompatMode::Prince);
        assert_eq!(
            projected.projection_serialization(),
            "@media print { .fn { display: block; float: -bd-prince-page-footnote } }"
        );
    }
}

#[cfg(test)]
mod internal_stylesheet_root_tests {
    use stylo_cssom_model::{
        InternalStylesheetRoot, RuleDeclaration, RuleGrammar, RuleNode, StyleOrigin,
    };

    use super::{CompatMode, compat_builtin_counter_stylesheet_root, project_compat_root};

    #[test]
    fn compatibility_projection_rewrites_retained_shorthand_tokens() {
        let css = "@page:right{background-position:calc(var(--x) - 100-ro-pw)}";
        let parsed = crate::authored_rules::ParsedStylesheet::parse(css);
        let authored = InternalStylesheetRoot::new(StyleOrigin::Author, parsed.rule_nodes());
        let (projected, warnings) = project_compat_root(&authored, CompatMode::PdfReactor);
        assert!(warnings.is_empty());
        let block = projected.rules()[0].payload().declaration_block().unwrap();
        assert_eq!(block.declarations().len(), 2);
        for declaration in block.declarations() {
            let pending = declaration.pending_substitution().unwrap();
            assert_eq!(pending.tokens(), "calc(var(--x) - 100-bd-pw)");
        }
        assert_eq!(authored.projection_serialization(), css);
    }

    #[test]
    fn vendor_and_compatibility_projections_retain_typed_rule_grammars() {
        assert_eq!(
            compat_builtin_counter_stylesheet_root(CompatMode::Prince)
                .expect("Prince compatibility must supply its counter styles")
                .projection_serialization(),
            "@counter-style asterisks { system: symbolic; symbols: \"*\"; suffix: \" \"; }",
        );
        assert!(compat_builtin_counter_stylesheet_root(CompatMode::None).is_none());
        let counters = compat_builtin_counter_stylesheet_root(CompatMode::PdfReactor)
            .expect("PDFreactor compatibility must supply its counter styles");
        assert_eq!(
            counters.projection_serialization(),
            concat!(
                "@counter-style asterisks { system: symbolic; symbols: \"*\"; suffix: \" \"; }\n",
                "@counter-style -ro-footnote { system: symbolic; symbols: \"*\" \"\\2051 \" \"\\2020 \" \"\\2021 \"; suffix: \" \"; }",
            )
        );
        assert!(
            counters
                .rules()
                .iter()
                .all(|rule| rule.grammar() == RuleGrammar::CounterStyle)
        );

        let authored = InternalStylesheetRoot::new(
            StyleOrigin::Author,
            [RuleNode::internal_style(
                "p",
                [RuleDeclaration::new("float", "-ro-top")],
            )],
        );
        let (projection, warnings) = project_compat_root(&authored, CompatMode::PdfReactor);
        assert!(warnings.is_empty());
        assert_eq!(projection.rules()[0].grammar(), RuleGrammar::Style);
        assert!(
            projection
                .projection_serialization()
                .contains("float: -bd-top")
        );
    }

    #[test]
    fn compatibility_projection_retains_namespace_context_across_rules() {
        let parsed = crate::authored_rules::ParsedStylesheet::parse(
            "@namespace Foo 'y'; @namespace foo 'x'; Foo|test { background: lime }",
        );
        let authored =
            InternalStylesheetRoot::new(StyleOrigin::Author, parsed.rule_nodes().to_vec());

        let (projection, warnings) = project_compat_root(&authored, CompatMode::None);

        assert!(warnings.is_empty());
        assert_eq!(
            projection
                .rules()
                .iter()
                .map(RuleNode::grammar)
                .collect::<Vec<_>>(),
            [
                RuleGrammar::Namespace,
                RuleGrammar::Namespace,
                RuleGrammar::Style
            ]
        );
        assert!(projection.projection_serialization().contains("Foo|test"));
    }

    #[test]
    fn compatibility_projection_preserves_named_rule_source_identity() {
        let parsed = crate::authored_rules::ParsedStylesheet::parse(
            "@media all { @position-try --side { left:1px } .other { float:-ro-top } }",
        );
        let source = InternalStylesheetRoot::new(StyleOrigin::Author, parsed.rule_nodes());
        let original = source.rules()[0].payload().nested()[0]
            .payload()
            .source_stamp()
            .unwrap();
        for compat in [CompatMode::None, CompatMode::PdfReactor] {
            let (projection, _) = project_compat_root(&source, compat);
            assert_eq!(
                projection.rules()[0].payload().nested()[0]
                    .payload()
                    .source_stamp(),
                Some(original),
                "{compat:?}"
            );
            if compat == CompatMode::PdfReactor {
                let projected = crate::rule_parser::ParsedCssRule::parse_stylesheet(
                    &projection.projection_serialization(),
                );
                let nested = projected[0].nested_rules().expect("projected media rules");
                assert_eq!(
                    nested[1].declaration_value("float").as_deref(),
                    Some("-bd-top")
                );
            }
        }
    }

    #[test]
    fn compatibility_projection_separates_generated_rules_from_contextual_sources() {
        let parsed = crate::authored_rules::ParsedStylesheet::parse(concat!(
            "@namespace ink 'urn:ink'; @media all {",
            "@position-try --side { left:1px }",
            "ink|p { margin:var(--space); color:-ro-spot('Ink',50%,rgb(1,2,3)); -prince-pdf-profile:PDF/A-1b }",
            "ink|div { color:-ro-spot('Ink',75%,rgb(4,5,6)) } }",
        ));
        let source = InternalStylesheetRoot::new(StyleOrigin::Author, parsed.rule_nodes());
        let original = source.rules()[1].payload().nested();
        let original_block = original[1]
            .payload()
            .declaration_block()
            .expect("pending style block");
        assert!(
            original_block
                .declarations()
                .iter()
                .any(|declaration| declaration.pending_substitution().is_some())
        );
        let expected_warnings =
            super::translate_compat(&source.projection_serialization(), CompatMode::PdfReactor)
                .warnings;
        assert!(
            !expected_warnings.is_empty(),
            "warning-location control must exercise a warning"
        );

        let (projection, warnings) = project_compat_root(&source, CompatMode::PdfReactor);
        assert_eq!(warnings, expected_warnings);
        assert_eq!(
            projection
                .rules()
                .iter()
                .map(RuleNode::grammar)
                .collect::<Vec<_>>(),
            [
                RuleGrammar::Namespace,
                RuleGrammar::Media,
                RuleGrammar::BdColour
            ],
            "the colour definition is emitted once at the root, not inside an authored source",
        );
        let projected = projection.rules()[1].payload().nested();
        assert_eq!(projected.len(), original.len());
        assert_eq!(
            projected[0].payload().source_stamp(),
            original[0].payload().source_stamp()
        );
        assert_eq!(
            projected[1].payload().declaration_block(),
            Some(original_block)
        );
        for source in std::iter::once(&projection.rules()[1]).chain(projected.iter()) {
            assert!(!source.projection_serialization().contains("@-bd-colour"));
        }
        let generated = projection.rules()[2].projection_serialization();
        assert!(generated.contains("Ink"));
        assert!(
            generated.contains("rgb(1,2,3)"),
            "the first definition wins: {generated}"
        );
        assert!(
            projection.rules()[1]
                .projection_serialization()
                .contains("-bd-spot(Ink, 50%)")
        );
    }
}

fn rewrite_pdfreactor_page_float_keywords(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    if !mentions_ident(css, "float") {
        return None;
    }
    rewrite_declaration_value_idents(
        css,
        b"float",
        &[(b"-ro-bottom", "-bd-bottom"), (b"-ro-top", "-bd-top")],
    )
}

fn rewrite_pdfreactor_font_size_adjust_from_font(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor)
        || !mentions_ident(css, "font-size-adjust")
        || !mentions_ident(css, "-ro-from-font")
    {
        return None;
    }

    rewrite_declaration_value_idents(css, b"font-size-adjust", &[(b"-ro-from-font", "from-font")])
}

fn rewrite_pdfreactor_text_overflow_scale_down(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor)
        || !mentions_ident(css, "text-overflow")
        || !mentions_ident(css, "-ro-scale-down")
    {
        return None;
    }

    rewrite_declaration_value_idents(
        css,
        b"text-overflow",
        &[(b"-ro-scale-down", "-bd-scale-down")],
    )
}

/// PDFreactor 12.7.2 sets `oblique` in the italic face and ignores a `font-style` or `font` declaration that gives
/// an oblique angle.
fn rewrite_pdfreactor_oblique_font_style(css: &str, compat: CompatMode) -> Option<String> {
    const PROPERTIES: [&[u8]; 2] = [b"font-style", b"font"];
    if !matches!(compat, CompatMode::PdfReactor) || !mentions_ident(css, "oblique") {
        return None;
    }
    let dropped = drop_declarations(css, &PROPERTIES, has_oblique_angle);
    let working = dropped.as_deref().unwrap_or(css);
    PROPERTIES
        .iter()
        .fold(None, |rewritten: Option<String>, property| {
            rewrite_declaration_value_idents(
                rewritten.as_deref().unwrap_or(working),
                property,
                &[(b"oblique", "italic")],
            )
            .or(rewritten)
        })
        .or(dropped)
}

fn has_oblique_angle(value: &str) -> bool {
    let mut input = ParserInput::new(value);
    let mut parser = Parser::new(&mut input);
    let mut follows_oblique = false;
    while let Ok(token) = parser.next() {
        match token {
            Token::Dimension { unit, .. }
                if follows_oblique
                    && ["deg", "grad", "rad", "turn"]
                        .iter()
                        .any(|angle| unit.eq_ignore_ascii_case(angle)) =>
            {
                return true;
            },
            Token::Ident(name) => follows_oblique = name.eq_ignore_ascii_case("oblique"),
            _ => follows_oblique = false,
        }
    }
    false
}

/// Removes each declaration of one of `properties` whose value satisfies `drops`.
fn drop_declarations(
    css: &str,
    properties: &[&[u8]],
    drops: impl Fn(&str) -> bool,
) -> Option<String> {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut changed = false;
    while i < bytes.len() {
        if let Some(next) = copy_opaque_token(css, i, &mut out) {
            i = next;
            continue;
        }
        if let Some(property) = properties
            .iter()
            .find(|property| ident_at(bytes, i, property))
        {
            let colon = (i + property.len()..bytes.len())
                .find(|&at| !bytes[at].is_ascii_whitespace())
                .filter(|&at| bytes[at] == b':');
            if let Some(colon) = colon {
                let value_end = declaration_value_end(css, colon + 1);
                if drops(&css[colon + 1..value_end]) {
                    i = value_end + usize::from(bytes.get(value_end) == Some(&b';'));
                    changed = true;
                    continue;
                }
            }
        }
        let Some(ch) = css[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

fn declaration_value_end(css: &str, start: usize) -> usize {
    let bytes = css.as_bytes();
    let mut depth = 0usize;
    let mut i = start;
    let mut scratch = String::new();
    while i < bytes.len() {
        if let Some(next) = copy_opaque_token(css, i, &mut scratch) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b';' | b'}' if depth == 0 => return i,
            _ => {},
        }
        i += 1;
    }
    i
}

fn rewrite_pdfreactor_marks_bleed_keyword(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor)
        || !mentions_ident(css, "marks")
        || !mentions_ident(css, "-ro-bleed")
    {
        return None;
    }

    rewrite_declaration_value_idents(css, b"marks", &[(b"-ro-bleed", "bleed")])
}

fn rewrite_pdfreactor_background_origin(css: &str, compat: CompatMode) -> Option<String> {
    if !matches!(compat, CompatMode::PdfReactor) {
        return None;
    }
    const PROPERTY: &[u8] = b"background-origin";
    const VALUE: &[u8] = b"-ro-page-box";
    let bleed =
        rewrite_declaration_value_idents(css, PROPERTY, &[(b"-ro-bleed-box", "-bd-bleed-box")]);
    let css = bleed.as_deref().unwrap_or(css);
    if !mentions_ident(css, "-ro-page-box") {
        return bleed;
    }
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut changed = false;
    while i < bytes.len() {
        if let Some(next) = copy_opaque_token(css, i, &mut out) {
            i = next;
            continue;
        }
        if !ident_at(bytes, i, PROPERTY) {
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let mut cursor = i + PROPERTY.len();
        while bytes.get(cursor).is_some_and(u8::is_ascii_whitespace) {
            cursor += 1;
        }
        if bytes.get(cursor) != Some(&b':') {
            out.push_str(&css[i..i + PROPERTY.len()]);
            i += PROPERTY.len();
            continue;
        }
        cursor += 1;
        while bytes.get(cursor).is_some_and(u8::is_ascii_whitespace) {
            cursor += 1;
        }
        if !ident_at(bytes, cursor, VALUE) {
            out.push_str(&css[i..cursor]);
            i = cursor;
            continue;
        }
        let mut after = cursor + VALUE.len();
        while bytes.get(after).is_some_and(u8::is_ascii_whitespace) {
            after += 1;
        }
        let terminated = after >= bytes.len() || matches!(bytes[after], b';' | b'}' | b'!');
        if !terminated {
            out.push_str(&css[i..cursor]);
            i = cursor;
            continue;
        }
        out.push_str("background-attachment: fixed");
        i = cursor + VALUE.len();
        changed = true;
    }
    changed.then_some(out).or(bleed)
}

fn copy_opaque_token(css: &str, at: usize, out: &mut String) -> Option<usize> {
    let bytes = css.as_bytes();
    let end = match bytes[at] {
        quote @ (b'"' | b'\'') => {
            let mut j = at + 1;
            let closed = loop {
                match bytes.get(j) {
                    None => break j,

                    Some(b'\n') => break j,
                    Some(92) => j += 2,
                    Some(&b) if b == quote => break j + 1,
                    Some(_) => j += 1,
                }
            };

            closed.min(bytes.len())
        },
        b'/' if bytes.get(at + 1) == Some(&b'*') => css[at + 2..]
            .find("*/")
            .map_or(bytes.len(), |k| at + 2 + k + 2),
        _ => return None,
    };
    out.push_str(&css[at..end]);
    Some(end)
}

fn ident_at(bytes: &[u8], at: usize, needle: &[u8]) -> bool {
    bytes.len() >= at + needle.len()
        && bytes[at..at + needle.len()].eq_ignore_ascii_case(needle)
        && !(at > 0 && is_name_continuation_byte(bytes[at - 1]))
        && bytes
            .get(at + needle.len())
            .is_none_or(|&b| !is_name_continuation_byte(b))
}

/// The identifiers of a declaration value that a keyword rewrite may replace.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ValueGrammar {
    /// Every identifier outside a function is a keyword.
    Keywords,
    /// A comma-separated list of `<custom-ident> <component>+` pairs: each pair's name is never a keyword.
    NamedPairs,
}

fn rewrite_declaration_value_idents(
    css: &str,
    property: &[u8],
    replacements: &[(&[u8], &str)],
) -> Option<String> {
    rewrite_declaration_value_idents_in(css, property, replacements, ValueGrammar::Keywords)
}

fn rewrite_declaration_value_idents_in(
    css: &str,
    property: &[u8],
    replacements: &[(&[u8], &str)],
    grammar: ValueGrammar,
) -> Option<String> {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut changed = false;

    while i < bytes.len() {
        if let Some(next) = copy_opaque_token(css, i, &mut out) {
            i = next;
            continue;
        }
        if !ident_at(bytes, i, property) {
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        out.push_str(&css[i..i + property.len()]);
        i += property.len();

        let mut colon = i;
        while bytes.get(colon).is_some_and(u8::is_ascii_whitespace) {
            colon += 1;
        }
        if bytes.get(colon) != Some(&b':') {
            continue;
        }
        out.push_str(&css[i..=colon]);
        i = colon + 1;
        let mut depth = 0usize;
        let mut expects_name = grammar == ValueGrammar::NamedPairs;

        while i < bytes.len() && bytes[i] != b';' && bytes[i] != b'}' {
            if let Some(next) = copy_opaque_token(css, i, &mut out) {
                i = next;
                continue;
            }
            match bytes[i] {
                b'(' => depth += 1,
                b')' => depth = depth.saturating_sub(1),
                b',' if depth == 0 => expects_name = grammar == ValueGrammar::NamedPairs,
                b if expects_name && is_name_continuation_byte(b) => {
                    let end = (i..bytes.len())
                        .find(|&at| !is_name_continuation_byte(bytes[at]))
                        .unwrap_or(bytes.len());
                    out.push_str(&css[i..end]);
                    i = end;
                    expects_name = false;
                    continue;
                },
                _ => {},
            }

            let is_function_argument = out.trim_end().ends_with('(');
            if !is_function_argument
                && let Some((needle, replacement)) = replacements
                    .iter()
                    .find(|(needle, _)| ident_at(bytes, i, needle))
            {
                out.push_str(replacement);
                i += needle.len();
                changed = true;
                continue;
            }
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
        }
    }

    changed.then_some(out)
}

fn rewrite_css_identifier_tokens(
    value: &str,
    replacement_for: impl Fn(&str) -> Option<&'static str>,
) -> Option<String> {
    struct TokenReplacement {
        start_byte: usize,
        end_byte: usize,
        replacement: String,
    }

    let mut input = ParserInput::new(value);
    let mut parser = Parser::new(&mut input);
    let mut replacements = Vec::<TokenReplacement>::new();

    loop {
        let start = parser.position().byte_index();
        let token = match parser.next_including_whitespace_and_comments() {
            Ok(token) => token.clone(),
            Err(_) => break,
        };
        let end = parser.position().byte_index();

        match token {
            Token::Ident(name) => {
                if let Some(replacement) = replacement_for(name.as_ref()) {
                    replacements.push(TokenReplacement {
                        start_byte: start,
                        end_byte: end,
                        replacement: replacement.to_string(),
                    });
                }
            },
            Token::QuotedString(name) => {
                if let Some(replacement) = replacement_for(name.as_ref()) {
                    let quote = value.as_bytes().get(start).copied().unwrap_or(b'"');
                    let quote = if matches!(quote, b'\'' | b'"') {
                        quote
                    } else {
                        b'"'
                    };
                    replacements.push(TokenReplacement {
                        start_byte: start,
                        end_byte: end,
                        replacement: format!(
                            "{}{replacement}{}",
                            char::from(quote),
                            char::from(quote)
                        ),
                    });
                }
            },
            Token::Function(_)
            | Token::ParenthesisBlock
            | Token::SquareBracketBlock
            | Token::CurlyBracketBlock => {
                let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'_, ()>> {
                    while inner.next_including_whitespace_and_comments().is_ok() {}
                    Ok(())
                });
            },
            _ => {},
        }
    }

    if replacements.is_empty() {
        return None;
    }

    let mut out = String::with_capacity(value.len());
    let mut cursor = 0usize;
    for replacement in replacements {
        out.push_str(&value[cursor..replacement.start_byte]);
        out.push_str(&replacement.replacement);
        cursor = replacement.end_byte;
    }
    out.push_str(&value[cursor..]);
    Some(out)
}

pub(crate) fn rewrite_pdfreactor_font_family_value(value: &str) -> Option<String> {
    fn native_alias(name: &str) -> Option<&'static str> {
        if name.eq_ignore_ascii_case("-ro-color-emoji") {
            Some("-bd-color-emoji")
        } else if name.eq_ignore_ascii_case("-ro-emoji") {
            Some("-bd-emoji")
        } else {
            None
        }
    }

    rewrite_css_identifier_tokens(value, native_alias)
}

fn rewrite_string_set_keywords(css: &str, compat: CompatMode) -> Option<String> {
    let keywords: &[(&[u8], &str)] = match compat {
        CompatMode::None | CompatMode::Chromium | CompatMode::WeasyPrint => return None,
        CompatMode::PdfReactor => &[
            (b"self", "content(text)"),
            (b"first-letter", "content(first-letter)"),
            (b"before", "content(before)"),
            (b"after", "content(after)"),
        ],
        CompatMode::Prince => &[(b"contents", "content(text)")],
    };
    if !mentions_ident(css, "string-set") {
        return None;
    }

    rewrite_declaration_value_idents_in(css, b"string-set", keywords, ValueGrammar::NamedPairs)
}

fn mentions_ident(css: &str, name: &str) -> bool {
    let bytes = css.as_bytes();
    let needle = name.as_bytes();
    (0..bytes.len()).any(|at| ident_at(bytes, at, needle))
}

#[inline]
fn is_at_keyword_boundary(next: Option<u8>) -> bool {
    match next {
        None => true,
        Some(b) => !is_name_continuation_byte(b),
    }
}

#[inline]
fn is_name_continuation_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b >= 0x80
}

#[derive(Debug, Clone)]
struct Injection {
    before_close_byte: usize,
    native_declaration: String,
}

#[derive(Debug, Clone)]
struct ValueReplacement {
    start_byte: usize,
    end_byte: usize,
    replacement: String,
}

#[derive(Debug, Clone)]
struct TailDescriptor {
    native_declaration: String,
}

struct TranslateState {
    compat: CompatMode,
    injections: Vec<Injection>,
    value_replacements: Vec<ValueReplacement>,
    tail_descriptors: Vec<TailDescriptor>,
    warnings: Vec<CompatWarning>,

    at_page_depth: u32,
    at_footnote_depth: u32,

    at_font_face_depth: u32,
}

fn walk_top_level<'i>(parser: &mut Parser<'i, '_>, state: &mut TranslateState, full_css: &str) {
    loop {
        parser.skip_whitespace();
        let snapshot = parser.state();
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::AtKeyword(ref name) if engine_ignores_at_rule(state.compat, name) => {
                    skip_at_rule(parser);
                    state.value_replacements.push(ValueReplacement {
                        start_byte: snapshot.position().byte_index(),
                        end_byte: parser.position().byte_index(),
                        replacement: String::new(),
                    });
                },
                Token::AtKeyword(ref name)
                    if state.compat == CompatMode::Prince
                        && name.eq_ignore_ascii_case("prince-quirks") =>
                {
                    if parser
                        .try_parse(|input| {
                            input.expect_ident_matching("line-height-12")?;
                            if !input.is_exhausted() {
                                input.expect_semicolon()?;
                            }
                            Ok::<_, cssparser::BasicParseError<'_>>(())
                        })
                        .is_ok()
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: snapshot.position().byte_index(),
                            end_byte: parser.position().byte_index(),
                            replacement: ":root { -bd-line-height-quirk: one-point-two }"
                                .to_owned(),
                        });
                    } else {
                        consume_at_rule(parser, state, full_css, name.as_ref());
                    }
                },
                Token::AtKeyword(ref name) => {
                    consume_at_rule(parser, state, full_css, name.as_ref());
                },
                Token::WhiteSpace(_) | Token::Comment(_) => {},
                Token::CloseCurlyBracket => {
                    parser.reset(&snapshot);
                    return;
                },
                _ => {
                    parser.reset(&snapshot);
                    if walk_qualified_rule(parser, state, full_css).is_err() {
                        return;
                    }
                },
            },
            Err(_) => return,
        }
    }
}

/// Prince 16.2 resolves the viewport units of the page context against the page area: in `@page` they become the
/// moegoe page-area units, which the page context allows.
fn rewrite_page_viewport_units(value: &str) -> Option<String> {
    let mut units = Vec::new();
    let mut input = ParserInput::new(value);
    let mut parser = Parser::new(&mut input);
    collect_page_viewport_units(&mut parser, &mut units);
    if units.is_empty() {
        return None;
    }
    let mut rewritten = String::with_capacity(value.len() + 4 * units.len());
    let mut cursor = 0;
    for (unit_end, unit_len, page_area_unit) in units {
        rewritten.push_str(&value[cursor..unit_end - unit_len]);
        rewritten.push_str(page_area_unit);
        cursor = unit_end;
    }
    rewritten.push_str(&value[cursor..]);
    Some(rewritten)
}

fn collect_page_viewport_units<'i>(
    parser: &mut Parser<'i, '_>,
    units: &mut Vec<(usize, usize, &'static str)>,
) {
    while let Ok(token) = parser.next_including_whitespace_and_comments() {
        match token.clone() {
            Token::Dimension { unit, .. } => {
                let page_area_unit = match unit.to_ascii_lowercase().as_str() {
                    "vw" => "-bd-aw",
                    "vh" => "-bd-ah",
                    "vmin" => "-bd-amin",
                    "vmax" => "-bd-amax",
                    _ => continue,
                };
                units.push((parser.position().byte_index(), unit.len(), page_area_unit));
            },
            Token::Function(_)
            | Token::ParenthesisBlock
            | Token::SquareBracketBlock
            | Token::CurlyBracketBlock => {
                let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                    collect_page_viewport_units(inner, units);
                    Ok(())
                });
            },
            _ => {},
        }
    }
}

/// Prince 16.2 clips the top border of the footnote area to `border-clip` when it is a single length, as the footnote
/// rule length; it ignores percentages and lists of parts.
fn is_single_length(value: &str) -> bool {
    let mut input = ParserInput::new(value);
    let mut parser = Parser::new(&mut input);
    let length = matches!(
        parser.next(),
        Ok(Token::Dimension { .. }) | Ok(Token::Number { value: 0., .. })
    );
    length && parser.is_exhausted()
}

/// Prince 16.2 does not know `@counter-style` ("unknown '@counter-style' rule").
fn engine_ignores_at_rule(compat: CompatMode, at_keyword: &str) -> bool {
    compat == CompatMode::Prince && at_keyword.eq_ignore_ascii_case("counter-style")
}

fn skip_at_rule<'i>(parser: &mut Parser<'i, '_>) {
    while let Ok(token) = parser.next_including_whitespace_and_comments() {
        match token {
            Token::Semicolon => return,
            Token::CurlyBracketBlock => {
                let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                    while inner.next_including_whitespace_and_comments().is_ok() {}
                    Ok(())
                });
                return;
            },
            _ => {},
        }
    }
}

/// Declarations rejected by the reference engine before the cascade.
fn engine_ignores_declaration(compat: CompatMode, name: &str, value: &str) -> bool {
    use style::properties::PropertyDeclaration;
    use style::properties::longhands::text_decoration_style::SpecifiedValue as DecorationStyle;
    use style::values::generics::text::NumberOrAuto;

    let declarations = || {
        crate::declaration_parser::parse_inline_style_block(
            &format!("{name}:{value}"),
            selectors::matching::QuirksMode::NoQuirks,
        )
    };
    if compat == CompatMode::Prince
        && name.eq_ignore_ascii_case("display")
        && declarations()
            .as_typed()
            .declarations()
            .iter()
            .any(PropertyDeclaration::uses_block_flow_root)
    {
        return true;
    }
    match compat {
        CompatMode::None | CompatMode::WeasyPrint => false,
        CompatMode::Chromium => {
            [
                "grid",
                "grid-template",
                "grid-template-rows",
                "grid-template-columns",
            ]
            .iter()
            .any(|property| name.eq_ignore_ascii_case(property))
                && declarations()
                    .as_typed()
                    .declarations()
                    .iter()
                    .any(style::properties::PropertyDeclaration::uses_intrinsic_grid_repetition)
        },
        CompatMode::PdfReactor => {
            name.eq_ignore_ascii_case("footnote-policy")
                || name.eq_ignore_ascii_case("hanging-punctuation")
                || name.eq_ignore_ascii_case("font-variant-caps")
                || name.eq_ignore_ascii_case("inset")
                || name.eq_ignore_ascii_case("aspect-ratio")
                || name.eq_ignore_ascii_case("word-break")
                || ([
                    "display",
                    "text-decoration",
                    "text-decoration-style",
                    "font-variant",
                ]
                .iter()
                .any(|property| name.eq_ignore_ascii_case(property))
                    && declarations()
                        .as_typed()
                        .declarations()
                        .iter()
                        .any(|declaration| match declaration {
                            PropertyDeclaration::Display(display) => {
                                display.is_ruby_type() || declaration.uses_block_flow_root()
                            },
                            PropertyDeclaration::TextDecorationStyle(DecorationStyle::Wavy) => true,
                            PropertyDeclaration::FontVariantCaps(
                                style::computed_values::font_variant_caps::T::AllSmallCaps,
                            ) => true,
                            _ => false,
                        }))
                || ([
                    "grid",
                    "grid-template",
                    "grid-template-rows",
                    "grid-template-columns",
                ]
                .iter()
                .any(|property| name.eq_ignore_ascii_case(property))
                    && declarations()
                        .as_typed()
                        .declarations()
                        .iter()
                        .any(style::properties::PropertyDeclaration::uses_subgrid))
                || (!name.starts_with("--")
                    && style::values::specified::calc::ComparisonFunctions::in_value(value).direct)
        },
        CompatMode::Prince => {
            name.eq_ignore_ascii_case("footnote-policy")
                || name.eq_ignore_ascii_case("hanging-punctuation")
                || name.eq_ignore_ascii_case("margin-break")
                || name.eq_ignore_ascii_case("text-wrap")
                || name.eq_ignore_ascii_case("text-wrap-mode")
                || name.eq_ignore_ascii_case("text-wrap-style")
                || name.eq_ignore_ascii_case("hyphenate-limit-chars")
                || (matches!(
                    prince_canonical_property(name).as_ref(),
                    "-prince-hyphenate-before" | "-prince-hyphenate-after"
                ) && value.trim().parse::<i32>().is_ok_and(|minimum| minimum < 2))
                || ((name.eq_ignore_ascii_case("hyphenate-before")
                    || name.eq_ignore_ascii_case("hyphenate-after"))
                    && declarations()
                        .as_typed()
                        .declarations()
                        .iter()
                        .any(|declaration| {
                            matches!(declaration,
                                PropertyDeclaration::HyphenateBefore(NumberOrAuto::Number(minimum))
                                | PropertyDeclaration::HyphenateAfter(NumberOrAuto::Number(minimum))
                                if minimum.value() < 2
                            )
                        }))
                || name.eq_ignore_ascii_case("-webkit-background-size")
                || ((name.eq_ignore_ascii_case("list-style-type")
                    || name.eq_ignore_ascii_case("list-style"))
                    && names_list_style_type_unsupported_by_prince(value))
                || prince_symbols_functions(value)
                    .iter()
                    .any(|(_, symbols)| symbols.is_none())
        },
    }
}

/// The list style types of Prince 16.2: it drops a declaration with another type or a string.
const PRINCE_LIST_STYLE_TYPES: &[&str] = &[
    "none",
    "disc",
    "circle",
    "square",
    "decimal",
    "decimal-leading-zero",
    "lower-roman",
    "upper-roman",
    "lower-greek",
    "upper-greek",
    "lower-alpha",
    "lower-latin",
    "upper-alpha",
    "upper-latin",
    "cjk-decimal",
    "arabic-indic",
    "persian",
    "urdu",
    "japanese-informal",
    "japanese-formal",
    "simp-chinese-informal",
    "simp-chinese-formal",
    "trad-chinese-informal",
    "trad-chinese-formal",
    "asterisks",
];

fn names_list_style_type_unsupported_by_prince(value: &str) -> bool {
    let mut input = ParserInput::new(value);
    let mut parser = Parser::new(&mut input);
    let mut unsupported = false;
    while let Ok(token) = parser.next() {
        match token {
            Token::Ident(ident) => {
                let ident = ident.to_ascii_lowercase();
                if matches!(
                    ident.as_str(),
                    "inherit" | "initial" | "unset" | "revert" | "revert-layer"
                ) {
                    return false;
                }
                unsupported |= !matches!(ident.as_str(), "inside" | "outside")
                    && !PRINCE_LIST_STYLE_TYPES.contains(&ident.as_str());
            },
            Token::Function(name)
                if name.eq_ignore_ascii_case("var") || name.eq_ignore_ascii_case("env") =>
            {
                return false;
            },
            Token::QuotedString(_) => unsupported = true,
            _ => {},
        }
    }
    unsupported
}

/// The `symbols()` functions of a value with their byte ranges: Prince 16.2 takes strings separated by commas as a
/// fixed system from 1 (`symbols('*', '+')` is `symbols(fixed '*' '+')`); it drops a declaration with any other form,
/// none here.
fn prince_symbols_functions(value: &str) -> Vec<(std::ops::Range<usize>, Option<String>)> {
    let mut input = ParserInput::new(value);
    let mut functions = Vec::new();
    collect_prince_symbols_functions(&mut Parser::new(&mut input), &mut functions);
    functions
}

fn collect_prince_symbols_functions(
    parser: &mut Parser<'_, '_>,
    functions: &mut Vec<(std::ops::Range<usize>, Option<String>)>,
) {
    loop {
        parser.skip_whitespace();
        let start = parser.position().byte_index();
        let symbols = match parser.next() {
            Ok(Token::Function(name)) => name.eq_ignore_ascii_case("symbols"),
            Ok(Token::ParenthesisBlock | Token::SquareBracketBlock | Token::CurlyBracketBlock) => {
                false
            },
            Ok(_) => continue,
            Err(_) => return,
        };
        if !symbols {
            let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'_, ()>> {
                collect_prince_symbols_functions(inner, functions);
                Ok(())
            });
            continue;
        }
        let fixed = parser
            .parse_nested_block(|inner| -> Result<String, ParseError<'_, ()>> {
                let mut symbols = Vec::new();
                loop {
                    let symbol_start = inner.position();
                    inner.expect_string()?;
                    symbols.push(inner.slice_from(symbol_start).trim());
                    if inner.is_exhausted() {
                        return Ok(format!("symbols(fixed {})", symbols.join(" ")));
                    }
                    inner.expect_comma()?;
                }
            })
            .ok();
        functions.push((start..parser.position().byte_index(), fixed));
    }
}

/// Prince 16.2 `symbols()` in the standard form, see [`prince_symbols_functions`].
fn rewrite_prince_symbols(value: &str) -> Option<String> {
    let functions = prince_symbols_functions(value);
    if functions.is_empty() {
        return None;
    }
    let mut rewritten = String::with_capacity(value.len());
    let mut cursor = 0;
    for (range, fixed) in functions {
        rewritten.push_str(&value[cursor..range.start]);
        rewritten.push_str(fixed.as_deref()?);
        cursor = range.end;
    }
    rewritten.push_str(&value[cursor..]);
    Some(rewritten)
}

fn consume_at_rule<'i>(
    parser: &mut Parser<'i, '_>,
    state: &mut TranslateState,
    full_css: &str,
    at_keyword: &str,
) {
    let is_prince_pdf = at_keyword.eq_ignore_ascii_case("prince-pdf");

    let is_ro_preferences = at_keyword.eq_ignore_ascii_case("-ro-preferences");

    let is_page_at_rule = at_keyword.eq_ignore_ascii_case("page");
    let is_footnote_at_rule = at_keyword.eq_ignore_ascii_case("footnote");
    let is_font_face_at_rule = at_keyword.eq_ignore_ascii_case("font-face");

    let body_is_declaration_block = matches!(
        at_keyword.to_ascii_lowercase().as_str(),
        "page"
            | "font-face"
            | "top-left-corner"
            | "top-left"
            | "top-center"
            | "top-right"
            | "top-right-corner"
            | "left-top"
            | "left-middle"
            | "left-bottom"
            | "right-top"
            | "right-middle"
            | "right-bottom"
            | "bottom-left-corner"
            | "bottom-left"
            | "bottom-center"
            | "bottom-right"
            | "bottom-right-corner"
            | "footnote"
            | "sidenote"
            | "-bd-sidenote"
            | "-bd-colour"
    );

    let at_rule_location = parser.current_source_location();
    loop {
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::Semicolon => return,
                Token::CurlyBracketBlock => {
                    if is_prince_pdf && state.compat == CompatMode::Prince {
                        let _ =
                            parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                                scan_prince_pdf_descriptors(inner, state, full_css);
                                Ok(())
                            });
                    } else if is_ro_preferences && state.compat == CompatMode::PdfReactor {
                        let _ =
                            parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                                scan_ro_preferences_descriptors(inner, state, full_css);
                                Ok(())
                            });
                    } else if is_prince_pdf || is_ro_preferences {
                        let _ =
                            parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                                while inner.next_including_whitespace_and_comments().is_ok() {}
                                Ok(())
                            });
                        let required = if is_prince_pdf {
                            CompatMode::Prince
                        } else {
                            CompatMode::PdfReactor
                        };
                        state.warnings.push(CompatWarning {
                            kind: CompatWarningKind::UnknownVendor { required },
                            property: format!("@{at_keyword}"),
                            line: at_rule_location.line + 1,
                            column: at_rule_location.column,
                        });
                    } else if body_is_declaration_block {
                        if is_page_at_rule {
                            state.at_page_depth += 1;
                        }
                        if is_footnote_at_rule {
                            state.at_footnote_depth += 1;
                        }
                        if is_font_face_at_rule {
                            state.at_font_face_depth += 1;
                        }
                        let _ =
                            parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                                scan_block(inner, state, full_css);
                                Ok(())
                            });
                        if is_font_face_at_rule {
                            state.at_font_face_depth -= 1;
                        }
                        if is_page_at_rule {
                            state.at_page_depth -= 1;
                        }
                        if is_footnote_at_rule {
                            state.at_footnote_depth -= 1;
                        }
                    } else {
                        let _ =
                            parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                                walk_top_level(inner, state, full_css);
                                Ok(())
                            });
                    }
                    return;
                },
                _ => continue,
            },
            Err(_) => return,
        }
    }
}

fn walk_qualified_rule<'i>(
    parser: &mut Parser<'i, '_>,
    state: &mut TranslateState,
    full_css: &str,
) -> Result<(), ()> {
    let rule_start = parser.position().byte_index();
    loop {
        let token_start = parser.position().byte_index();
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::CurlyBracketBlock => {
                    let mut input = ParserInput::new(&full_css[rule_start..token_start]);
                    let rejected = state.compat == CompatMode::PdfReactor
                        && pdfreactor_rejects_selector(&mut Parser::new(&mut input));
                    let body_start = parser.position().byte_index();
                    let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                        if rejected {
                            while inner.next_including_whitespace_and_comments().is_ok() {}
                        } else {
                            scan_block(inner, state, full_css);
                        }
                        Ok(())
                    });
                    let after_close = parser.position().byte_index();
                    if rejected {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: rule_start,
                            end_byte: after_close,
                            replacement: String::new(),
                        });
                    }
                    let _ = (body_start, after_close);
                    return Ok(());
                },
                Token::Semicolon => return Ok(()),
                _ => continue,
            },
            Err(_) => return Err(()),
        }
    }
}

pub(crate) fn pdfreactor_rejects_selector(parser: &mut Parser<'_, '_>) -> bool {
    let mut colon = false;
    while let Ok(token) = parser.next_including_whitespace_and_comments() {
        match token.clone() {
            Token::Colon => colon = true,
            Token::Comment(_) => {},
            Token::Function(name) => {
                if colon && (name.eq_ignore_ascii_case("dir") || name.eq_ignore_ascii_case("has")) {
                    return true;
                }
                let nested = parser.parse_nested_block(|inner| {
                    let rejected = pdfreactor_rejects_selector(inner);
                    while inner.next_including_whitespace_and_comments().is_ok() {}
                    Ok::<_, ParseError<'_, ()>>(rejected)
                });
                if matches!(nested, Ok(true)) {
                    return true;
                }
                colon = false;
            },
            _ => colon = false,
        }
    }
    false
}

fn prince_opentype_declaration(value: &str) -> Option<String> {
    let mut source = ParserInput::new(value);
    let mut parser = Parser::new(&mut source);
    parser.expect_function_matching("prince-opentype").ok()?;
    let features = parser
        .parse_nested_block(|input| -> Result<Vec<String>, ParseError<'_, ()>> {
            input.parse_comma_separated(|input| {
                let (tag, value) = match input.next()?.clone() {
                    Token::Ident(name) => {
                        let tag = name.get(..4).ok_or_else(|| input.new_custom_error(()))?;
                        let suffix = &name[4..];
                        let value = if suffix.is_empty() {
                            1
                        } else {
                            suffix
                                .parse::<i32>()
                                .map_err(|_| input.new_custom_error(()))?
                        };
                        (tag.to_string(), value)
                    },
                    Token::Function(name) => {
                        let value =
                            input.parse_nested_block(|input| Ok(input.expect_integer()?))?;
                        (name.to_string(), value)
                    },
                    _ => return Err(input.new_custom_error(())),
                };
                if tag.len() != 4
                    || !tag.bytes().all(|byte| (0x20..=0x7e).contains(&byte))
                    || value < 0
                {
                    return Err(input.new_custom_error(()));
                }
                let mut feature = String::new();
                cssparser::serialize_string(&tag, &mut feature)
                    .map_err(|_| input.new_custom_error(()))?;
                feature.push_str(&format!(" {value}"));
                Ok(feature)
            })
        })
        .ok()?;
    let priority = if parser.try_parse(cssparser::parse_important).is_ok() {
        " !important"
    } else {
        ""
    };
    parser.expect_exhausted().ok()?;
    Some(format!(
        "font-variant: normal{priority}; -bd-font-variant-features: \"liga\" 0, \"clig\" 0, \"calt\" 0, {}{priority}",
        features.join(", ")
    ))
}

fn scan_block<'i>(parser: &mut Parser<'i, '_>, state: &mut TranslateState, full_css: &str) {
    loop {
        parser.skip_whitespace();
        let decl_start = parser.current_source_location();
        let decl_start_byte = parser.position().byte_index();
        let snapshot = parser.state();
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::Ident(ident) => {
                    let name = ident.as_ref().to_string();
                    let name_end_byte = parser.position().byte_index();
                    match parser.next() {
                        Ok(Token::Colon) => {},
                        _ => {
                            super::metadata::skip_to_decl_end(parser);
                            continue;
                        },
                    }
                    let value_start = parser.position().byte_index();
                    let value_end = skip_to_decl_end_byte(parser);
                    let value = &full_css[value_start..value_end];
                    let raw_value = value.trim();

                    if state.compat == CompatMode::Prince
                        && name.eq_ignore_ascii_case("font-variant")
                        && let Some(replacement) = prince_opentype_declaration(raw_value)
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: decl_start_byte,
                            end_byte: value_end,
                            replacement,
                        });
                        continue;
                    }

                    if state.compat == CompatMode::Prince
                        && [
                            "margin-outside",
                            "-prince-margin-outside",
                            "prince-margin-outside",
                            "margin-inside",
                            "-prince-margin-inside",
                        ]
                        .iter()
                        .any(|property| name.eq_ignore_ascii_case(property))
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: decl_start_byte,
                            end_byte: name_end_byte,
                            replacement: if name.eq_ignore_ascii_case("margin-inside")
                                || name.eq_ignore_ascii_case("-prince-margin-inside")
                            {
                                "-bd-margin-inside"
                            } else {
                                "-bd-margin-outside"
                            }
                            .to_string(),
                        });
                        continue;
                    }

                    if state.compat == CompatMode::Prince
                        && state.at_page_depth > 0
                        && name.eq_ignore_ascii_case("content")
                        && let Some(flow) = prince_flow_content_name(raw_value)
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: value_start,
                            end_byte: value_end,
                            replacement: value.replacen(raw_value, &format!("element({flow})"), 1),
                        });
                    }

                    if state.compat == CompatMode::Prince
                        && state.at_page_depth > 0
                        && (name.eq_ignore_ascii_case("bleed")
                            || name.eq_ignore_ascii_case("prince-bleed")
                            || name.eq_ignore_ascii_case("-prince-bleed"))
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: decl_start_byte,
                            end_byte: name_end_byte,
                            replacement: "-bd-prince-bleed".to_string(),
                        });
                    }

                    if state.compat == CompatMode::Prince
                        && state.at_footnote_depth > 0
                        && name.eq_ignore_ascii_case("border-clip")
                        && is_single_length(raw_value)
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: decl_start_byte,
                            end_byte: name_end_byte,
                            replacement: "-bd-footnote-rule-length".to_string(),
                        });
                    }

                    if engine_ignores_declaration(state.compat, &name, raw_value) {
                        let rest = &full_css[value_end..];
                        let after_semicolon = rest.strip_prefix(';').unwrap_or(rest);
                        state.value_replacements.push(ValueReplacement {
                            start_byte: decl_start_byte,
                            end_byte: full_css.len() - after_semicolon.trim_start().len(),
                            replacement: String::new(),
                        });
                        continue;
                    }

                    if state.compat == CompatMode::PdfReactor && !name.starts_with("--") {
                        let functions =
                            style::values::specified::calc::ComparisonFunctions::in_value(
                                raw_value,
                            );
                        if functions.nested && !functions.deferred {
                            use crate::declaration_parser::{
                                inline_style_property_is_important, parse_inline_style_block,
                            };
                            let block = parse_inline_style_block(
                                &format!("{name}:{raw_value}"),
                                selectors::matching::QuirksMode::NoQuirks,
                            );
                            if let Some(important) =
                                inline_style_property_is_important(&block, &name)
                            {
                                state.value_replacements.push(ValueReplacement {
                                    start_byte: value_start,
                                    end_byte: value_end,
                                    replacement: if important {
                                        " unset !important"
                                    } else {
                                        " unset"
                                    }
                                    .to_string(),
                                });
                                continue;
                            }
                        }
                    }

                    if state.compat == CompatMode::Prince
                        && name.eq_ignore_ascii_case("display")
                        && raw_value.eq_ignore_ascii_case("prince-footnote")
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: decl_start_byte,
                            end_byte: value_start + value.trim_end().len(),
                            replacement: "display: block; float: -bd-prince-page-footnote"
                                .to_string(),
                        });
                    }

                    if state.compat == CompatMode::Prince
                        && name.eq_ignore_ascii_case("line-height")
                    {
                        let mut input = ParserInput::new(raw_value);
                        let mut parser = Parser::new(&mut input);
                        if parser
                            .try_parse(|input| input.expect_ident_matching("none"))
                            .is_ok()
                        {
                            let important = parser.try_parse(cssparser::parse_important).is_ok();
                            if parser.is_exhausted() {
                                state.value_replacements.push(ValueReplacement {
                                    start_byte: value_start,
                                    end_byte: value_end,
                                    replacement: if important {
                                        " -bd-none !important"
                                    } else {
                                        " -bd-none"
                                    }
                                    .to_string(),
                                });
                            }
                        }
                    }

                    if state.compat == CompatMode::PdfReactor
                        && state.at_font_face_depth == 0
                        && name.eq_ignore_ascii_case("font-family")
                        && let Some(replacement) = rewrite_pdfreactor_font_family_value(value)
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: value_start,
                            end_byte: value_end,
                            replacement,
                        });
                    }

                    if state.compat == CompatMode::Prince
                        && let Some(replacement) = rewrite_prince_symbols(value)
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: value_start,
                            end_byte: value_end,
                            replacement,
                        });
                    }

                    if state.compat == CompatMode::Prince
                        && state.at_page_depth > 0
                        && let Some(replacement) = rewrite_page_viewport_units(value)
                    {
                        state.value_replacements.push(ValueReplacement {
                            start_byte: value_start,
                            end_byte: value_end,
                            replacement,
                        });
                    }

                    handle_property(
                        state,
                        full_css,
                        &name,
                        raw_value,
                        decl_start.line + 1,
                        decl_start.column,
                        BlockKind::StyleRule,
                    );
                },
                Token::AtKeyword(ref at_name)
                    if state.compat == CompatMode::Prince
                        && state.at_page_depth > 0
                        && at_name.eq_ignore_ascii_case("footnotes") =>
                {
                    state.value_replacements.push(ValueReplacement {
                        start_byte: decl_start_byte,
                        end_byte: parser.position().byte_index(),
                        replacement: "@footnote".to_string(),
                    });
                    consume_at_rule(parser, state, full_css, "footnote");
                },
                Token::AtKeyword(ref at_name) => {
                    consume_at_rule(parser, state, full_css, at_name.as_ref());
                },
                Token::CurlyBracketBlock => {
                    let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                        scan_block(inner, state, full_css);
                        Ok(())
                    });
                },
                Token::CloseCurlyBracket => {
                    parser.reset(&snapshot);
                    return;
                },
                Token::Semicolon | Token::WhiteSpace(_) | Token::Comment(_) => {},
                _ => {
                    super::metadata::skip_to_decl_end(parser);
                },
            },
            Err(_) => return,
        }
    }
}

fn scan_prince_pdf_descriptors<'i>(
    parser: &mut Parser<'i, '_>,
    state: &mut TranslateState,
    full_css: &str,
) {
    loop {
        parser.skip_whitespace();
        let decl_start = parser.current_source_location();
        let snapshot = parser.state();
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::Ident(ident) => {
                    let name = ident.as_ref().to_string();
                    match parser.next() {
                        Ok(Token::Colon) => {},
                        _ => {
                            super::metadata::skip_to_decl_end(parser);
                            continue;
                        },
                    }
                    let value_start = parser.position().byte_index();
                    let value_end = skip_to_decl_end_byte(parser);
                    let raw_value = full_css[value_start..value_end].trim();

                    handle_property(
                        state,
                        full_css,
                        &name,
                        raw_value,
                        decl_start.line + 1,
                        decl_start.column,
                        BlockKind::PrincePdfAtRule,
                    );
                },
                Token::CloseCurlyBracket => {
                    parser.reset(&snapshot);
                    return;
                },
                Token::Semicolon | Token::WhiteSpace(_) | Token::Comment(_) => {},
                _ => {
                    super::metadata::skip_to_decl_end(parser);
                },
            },
            Err(_) => return,
        }
    }
}

fn scan_ro_preferences_descriptors<'i>(
    parser: &mut Parser<'i, '_>,
    state: &mut TranslateState,
    full_css: &str,
) {
    loop {
        parser.skip_whitespace();
        let decl_start = parser.current_source_location();
        let snapshot = parser.state();
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::Ident(ident) => {
                    let name = ident.as_ref().to_string();
                    match parser.next() {
                        Ok(Token::Colon) => {},
                        _ => {
                            super::metadata::skip_to_decl_end(parser);
                            continue;
                        },
                    }
                    let value_start = parser.position().byte_index();
                    let value_end = skip_to_decl_end_byte(parser);
                    let raw_value = full_css[value_start..value_end].trim();

                    let lower = ascii_lower(&name);
                    let outcome = translate_ro_preferences_descriptor(&lower, raw_value);
                    let line = decl_start.line + 1;
                    let column = decl_start.column;
                    match outcome {
                        Translated::Native {
                            native_property,
                            native_value,
                        } => {
                            let native_decl = format!("{native_property}: {native_value};");
                            state.tail_descriptors.push(TailDescriptor {
                                native_declaration: native_decl,
                            });
                        },
                        Translated::Natives(pairs) => {
                            for (native_property, native_value) in pairs {
                                let native_decl = format!("{native_property}: {native_value};");
                                state.tail_descriptors.push(TailDescriptor {
                                    native_declaration: native_decl,
                                });
                            }
                        },
                        Translated::Satisfied => {},
                        Translated::ValueDropped => {
                            state.warnings.push(CompatWarning {
                                kind: CompatWarningKind::ValueDropped {
                                    value: raw_value.to_string(),
                                },
                                property: name.clone(),
                                line,
                                column,
                            });
                        },
                        Translated::PropertyDropped => {
                            state.warnings.push(CompatWarning {
                                kind: CompatWarningKind::PropertyDropped,
                                property: name.clone(),
                                line,
                                column,
                            });
                        },
                    }
                },
                Token::CloseCurlyBracket => {
                    parser.reset(&snapshot);
                    return;
                },
                Token::Semicolon | Token::WhiteSpace(_) | Token::Comment(_) => {},
                _ => {
                    super::metadata::skip_to_decl_end(parser);
                },
            },
            Err(_) => return,
        }
    }
}

fn translate_ro_preferences_descriptor(lower_name: &str, raw_value: &str) -> Translated {
    match lower_name {
        "page-layout" => {
            let v = collapse_whitespace_ascii_lower(raw_value);
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "1 column" | "one column" | "1 columns" | "one columns" => Some("one-column"),

                "2 column" | "two column" | "2 columns" | "two columns" => Some("two-column-left"),
                "1 page" | "one page" | "1 pages" | "one pages" => Some("single-page"),
                "2 page" | "two page" | "2 pages" | "two pages" => Some("two-page-right"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-viewer-page-layout",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "first-page-side" | "first-page-side-view" => {
            let v = ascii_lower(raw_value.trim());
            let valid = matches!(v.as_str(), "auto" | "left" | "right" | "verso" | "recto");
            if !valid {
                return Translated::ValueDropped;
            }
            let native_property = if lower_name == "first-page-side" {
                "-bd-first-page-side"
            } else {
                "-bd-first-page-side-view"
            };
            Translated::Native {
                native_property,
                native_value: v,
            }
        },

        "initial-page" | "pages-counter-offset" => {
            let v = raw_value.trim();

            if v.is_empty() {
                return Translated::ValueDropped;
            }
            let body = v
                .strip_prefix('+')
                .or_else(|| v.strip_prefix('-'))
                .unwrap_or(v);
            if !body.bytes().all(|b| b.is_ascii_digit()) {
                return Translated::ValueDropped;
            }
            let native_property = if lower_name == "initial-page" {
                "-bd-initial-page"
            } else {
                "-bd-pages-counter-offset"
            };
            Translated::Native {
                native_property,
                native_value: v.to_string(),
            }
        },

        "initial-zoom" => {
            let v = ascii_lower(raw_value.trim());
            let keyword_ok = matches!(
                v.as_str(),
                "auto"
                    | "fit-page"
                    | "fit-page-height"
                    | "fit-page-width"
                    | "fit-content"
                    | "fit-content-height"
                    | "fit-content-width"
            );

            let percentage_ok = if let Some(num) = v.strip_suffix('%') {
                !num.is_empty() && num.parse::<f32>().is_ok()
            } else {
                false
            };
            if !keyword_ok && !percentage_ok {
                return Translated::ValueDropped;
            }
            Translated::Native {
                native_property: "-bd-initial-zoom",
                native_value: v,
            }
        },

        "pdf-shape-optimization" => {
            let v = ascii_lower(raw_value.trim());
            let mapped = match v.as_str() {
                "visual" => Some("auto"),
                "none" => Some("none"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-shape-optimization",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "number-of-copies" => {
            let v = raw_value.trim();
            if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
                return Translated::ValueDropped;
            }
            Translated::Native {
                native_property: "-bd-pdf-viewer-num-copies",
                native_value: v.to_string(),
            }
        },

        "print-page-range" => {
            let v = collapse_whitespace_ascii_lower(raw_value);
            if v.is_empty() {
                return Translated::ValueDropped;
            }

            let ok = v
                .split(' ')
                .all(|tok| !tok.is_empty() && tok.bytes().all(|b| b.is_ascii_digit()));
            if !ok {
                return Translated::ValueDropped;
            }
            Translated::Native {
                native_property: "-bd-pdf-viewer-print-page-range",
                native_value: v,
            }
        },

        "view-area" | "view-clip" | "print-area" | "print-clip" => {
            let v = ascii_lower(raw_value.trim());
            let native_value = match v.as_str() {
                "auto" => Some("auto"),
                "mediabox" | "media-box" => Some("media-box"),
                "cropbox" | "crop-box" => Some("crop-box"),
                "bleedbox" | "bleed-box" => Some("bleed-box"),
                "trimbox" | "trim-box" => Some("trim-box"),
                "artbox" | "art-box" => Some("art-box"),
                _ => None,
            };
            match native_value {
                Some(native) => {
                    let native_property = match lower_name {
                        "view-area" => "-bd-pdf-viewer-view-area",
                        "view-clip" => "-bd-pdf-viewer-view-clip",
                        "print-area" => "-bd-pdf-viewer-print-area",
                        "print-clip" => "-bd-pdf-viewer-print-clip",
                        _ => unreachable!("matched on these four arms above"),
                    };
                    Translated::Native {
                        native_property,
                        native_value: native.to_string(),
                    }
                },
                None => Translated::ValueDropped,
            }
        },

        "pdf-script-action" => {
            let v = raw_value.trim();
            if v.is_empty() {
                return Translated::Native {
                    native_property: "-bd-pdf-open-action-script",
                    native_value: "none".to_string(),
                };
            }

            Translated::Native {
                native_property: "-bd-pdf-open-action-script",
                native_value: v.to_string(),
            }
        },
        _ => Translated::PropertyDropped,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    StyleRule,
    PrincePdfAtRule,
}

/// The flow name of a Prince `static(<name>)` or `static(<name>, start)` value: Prince takes the element out of the
/// normal flow into the named flow, as `position: running(<name>)` does.
fn prince_static_flow_name(raw_value: &str) -> Option<String> {
    let mut input = ParserInput::new(raw_value);
    let mut parser = Parser::new(&mut input);
    parser.skip_whitespace();
    let Token::Function(function_name) = parser.next().ok()?.clone() else {
        return None;
    };
    if !function_name.eq_ignore_ascii_case("static") {
        return None;
    }
    let name = parser
        .parse_nested_block(|inner| -> Result<String, ParseError<'_, ()>> {
            let name = inner.expect_ident_cloned()?.to_string();
            if inner.try_parse(|inner| inner.expect_comma()).is_ok() {
                inner.expect_ident_matching("start")?;
            }
            Ok(name)
        })
        .ok()?;
    parser.skip_whitespace();
    parser.is_exhausted().then_some(name)
}

/// The flow name of a Prince `flow(<name>)` margin box content, which `element(<name>)` shows.
fn prince_flow_content_name(raw_value: &str) -> Option<String> {
    let mut input = ParserInput::new(raw_value);
    let mut parser = Parser::new(&mut input);
    parser.skip_whitespace();
    let Token::Function(function_name) = parser.next().ok()?.clone() else {
        return None;
    };
    if !function_name.eq_ignore_ascii_case("flow") {
        return None;
    }
    let name = parser
        .parse_nested_block(|inner| -> Result<String, ParseError<'_, ()>> {
            Ok(inner.expect_ident_cloned()?.to_string())
        })
        .ok()?;
    parser.skip_whitespace();
    parser.is_exhausted().then_some(name)
}

fn pdfreactor_sidenote_float_native_value(raw_value: &str) -> Option<&'static str> {
    let mut input = ParserInput::new(raw_value);
    let mut parser = Parser::new(&mut input);
    parser.skip_whitespace();

    let Token::Function(function_name) = parser.next().ok()?.clone() else {
        return None;
    };
    if !function_name.eq_ignore_ascii_case("-ro-sidenote") {
        return None;
    }

    let native = parser
        .parse_nested_block(|inner| -> Result<&'static str, ParseError<'_, ()>> {
            inner.skip_whitespace();
            let side = inner.expect_ident_cloned()?;
            let native = if side.eq_ignore_ascii_case("left") {
                "leftnote"
            } else if side.eq_ignore_ascii_case("right") {
                "rightnote"
            } else if side.eq_ignore_ascii_case("inside") {
                "insidenote"
            } else if side.eq_ignore_ascii_case("outside") {
                "outsidenote"
            } else {
                return Err(inner.new_custom_error(()));
            };

            inner.skip_whitespace();
            if !inner.is_exhausted() {
                return Err(inner.new_custom_error(()));
            }
            Ok(native)
        })
        .ok()?;

    parser.skip_whitespace();
    parser.is_exhausted().then_some(native)
}

fn handle_property(
    state: &mut TranslateState,
    full_css: &str,
    property: &str,
    raw_value: &str,
    line: u32,
    column: u32,
    block: BlockKind,
) {
    let lower = ascii_lower(property);

    if matches!(state.compat, CompatMode::Prince)
        && matches!(lower.as_str(), "flow" | "-prince-flow")
        && matches!(block, BlockKind::StyleRule)
        && let Some(name) = prince_static_flow_name(raw_value)
    {
        let outcome = Translated::Native {
            native_property: "position",
            native_value: format!("running({name})"),
        };
        apply_translation_outcome(
            state, full_css, property, raw_value, line, column, block, outcome,
        );
        return;
    }

    if matches!(state.compat, CompatMode::Prince)
        && lower == "float"
        && matches!(block, BlockKind::StyleRule)
        && let Some(shorthand) = PrinceFloatShorthand::parse(raw_value)
        && shorthand.bare_spelling_needs_compat()
    {
        let outcome = shorthand.expand().map_or(
            Translated::ValueDropped,
            PrinceFloatLonghands::into_translated,
        );
        apply_translation_outcome(
            state, full_css, property, raw_value, line, column, block, outcome,
        );
        return;
    }

    if matches!(state.compat, CompatMode::PdfReactor)
        && lower == "float"
        && matches!(block, BlockKind::StyleRule)
        && let Some(native_value) = pdfreactor_sidenote_float_native_value(raw_value)
    {
        inject_native_declaration(
            state,
            block,
            full_css,
            line,
            column,
            format!("-bd-float-reference-sidenote: {native_value};"),
        );
        return;
    }

    if matches!(state.compat, CompatMode::PdfReactor)
        && lower == "-ro-marks"
        && state.at_page_depth > 0
        && matches!(block, BlockKind::StyleRule)
    {
        let trimmed = raw_value.trim();
        let tokens: Vec<&str> = trimmed.split_ascii_whitespace().collect();
        let has_bleed = tokens.iter().any(|t| t.eq_ignore_ascii_case("bleed"));
        if has_bleed {
            let kept: Vec<String> = tokens
                .iter()
                .filter(|t| !t.eq_ignore_ascii_case("bleed"))
                .map(|t| t.to_ascii_lowercase())
                .collect();

            let marks_value = if kept.is_empty() {
                "none".to_string()
            } else {
                kept.join(" ")
            };
            if let Some(close_byte) = find_containing_close_brace(full_css, line, column) {
                state.injections.push(Injection {
                    before_close_byte: close_byte,
                    native_declaration: format!("marks: {marks_value};"),
                });
                state.injections.push(Injection {
                    before_close_byte: close_byte,
                    native_declaration: "bleed: 6pt;".to_string(),
                });
            }
            return;
        }
    }

    if matches!(state.compat, CompatMode::Prince)
        && lower == "text-justify"
        && raw_value.trim().eq_ignore_ascii_case("prince-cjk")
    {
        if let BlockKind::StyleRule = block
            && let Some(close_byte) = find_containing_close_brace(full_css, line, column)
        {
            state.injections.push(Injection {
                before_close_byte: close_byte,
                native_declaration: "text-justify: -bd-cjk;".to_string(),
            });
        }
        return;
    }

    if matches!(state.compat, CompatMode::PdfReactor) && lower == "shape-outside" {
        if raw_value.trim().eq_ignore_ascii_case("-ro-self") {
            if let BlockKind::StyleRule = block
                && let Some(close_byte) = find_containing_close_brace(full_css, line, column)
            {
                state.injections.push(Injection {
                    before_close_byte: close_byte,
                    native_declaration: "shape-outside: -bd-self;".to_string(),
                });
            }
            return;
        }

        let collapsed: String = raw_value.chars().filter(|c| !c.is_whitespace()).collect();
        if collapsed.eq_ignore_ascii_case("attr(srcurl)")
            || collapsed.eq_ignore_ascii_case("attr(srctype(<url>))")
        {
            if let BlockKind::StyleRule = block
                && let Some(close_byte) = find_containing_close_brace(full_css, line, column)
            {
                state.injections.push(Injection {
                    before_close_byte: close_byte,
                    native_declaration: "shape-outside: var(--bd-self-src-image);".to_string(),
                });
            }
            return;
        }
    }

    if let Some(required) = required_compat_for(&lower) {
        if state.compat != required {
            if is_known_foreign(&lower) {
                state.warnings.push(CompatWarning {
                    kind: CompatWarningKind::UnknownVendor { required },
                    property: property.to_string(),
                    line,
                    column,
                });
            }
            return;
        }

        apply_translation_outcome(
            state,
            full_css,
            property,
            raw_value,
            line,
            column,
            block,
            translate_property(&lower, raw_value),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_translation_outcome(
    state: &mut TranslateState,
    full_css: &str,
    property: &str,
    raw_value: &str,
    line: u32,
    column: u32,
    block: BlockKind,
    outcome: Translated,
) {
    match outcome {
        Translated::Native {
            native_property,
            native_value,
        } => {
            let native_decl = format!("{native_property}: {native_value};");
            inject_native_declaration(state, block, full_css, line, column, native_decl);
        },
        Translated::Natives(pairs) => {
            for (native_property, native_value) in pairs {
                let native_decl = format!("{native_property}: {native_value};");
                inject_native_declaration(state, block, full_css, line, column, native_decl);
            }
        },
        Translated::Satisfied => {},
        Translated::ValueDropped => {
            state.warnings.push(CompatWarning {
                kind: CompatWarningKind::ValueDropped {
                    value: raw_value.to_string(),
                },
                property: property.to_string(),
                line,
                column,
            });
        },
        Translated::PropertyDropped => {
            state.warnings.push(CompatWarning {
                kind: CompatWarningKind::PropertyDropped,
                property: property.to_string(),
                line,
                column,
            });
        },
    }
}

fn translate_tab_size_extension(raw_value: &str) -> Translated {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return Translated::ValueDropped;
    }

    if trimmed.eq_ignore_ascii_case("nearest") {
        return Translated::Native {
            native_property: "-bd-tab-snap",
            native_value: "nearest".to_string(),
        };
    }

    let tokens: Vec<&str> = trimmed.split_ascii_whitespace().collect();
    match tokens.as_slice() {
        [single] => Translated::Native {
            native_property: "tab-size",
            native_value: (*single).to_string(),
        },

        many if many.len() >= 2 => {
            let stops = many
                .iter()
                .map(|len| format!("{len} left"))
                .collect::<Vec<_>>()
                .join(", ");
            Translated::Natives(vec![
                ("tab-size", many[0].to_string()),
                ("-bd-tab-stops", stops),
            ])
        },
        _ => Translated::ValueDropped,
    }
}

fn inject_native_declaration(
    state: &mut TranslateState,
    block: BlockKind,
    full_css: &str,
    line: u32,
    column: u32,
    native_decl: String,
) {
    match block {
        BlockKind::StyleRule => {
            let containing = find_containing_close_brace(full_css, line, column);
            if let Some(close_byte) = containing {
                state.injections.push(Injection {
                    before_close_byte: close_byte,
                    native_declaration: native_decl,
                });
            }
        },
        BlockKind::PrincePdfAtRule => {
            state.tail_descriptors.push(TailDescriptor {
                native_declaration: native_decl,
            });
        },
    }
}

enum Translated {
    Native {
        native_property: &'static str,
        native_value: String,
    },

    Natives(Vec<(&'static str, String)>),

    Satisfied,

    ValueDropped,

    PropertyDropped,
}

fn translate_prince_background_image_resolution(raw_value: &str) -> Translated {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return Translated::ValueDropped;
    }

    let mut parts = trimmed.splitn(2, ',');
    let primary = parts.next().unwrap_or("").trim();
    let fallback = parts.next().map(str::trim);
    let Some(primary_native) = map_prince_resolution_token(primary) else {
        return Translated::ValueDropped;
    };
    match fallback {
        None => Translated::Native {
            native_property: "-bd-image-resolution",
            native_value: primary_native,
        },
        Some(fb) => {
            if !primary.eq_ignore_ascii_case("auto") {
                return Translated::ValueDropped;
            }

            let fb_lower = fb.to_ascii_lowercase();
            let fb_resolution = if fb_lower == "auto" {
                None
            } else {
                match map_prince_resolution_token(fb) {
                    Some(value) => Some(value),
                    None => return Translated::ValueDropped,
                }
            };
            let native_value = match fb_resolution {
                None => primary_native,
                Some(fallback_native) => {
                    format!("{primary_native} {fallback_native}")
                },
            };
            Translated::Native {
                native_property: "-bd-image-resolution",
                native_value,
            }
        },
    }
}

fn map_prince_resolution_token(token: &str) -> Option<String> {
    let lower = token.to_ascii_lowercase();
    match lower.as_str() {
        "auto" => Some("from-image".to_string()),
        "normal" => Some("96dpi".to_string()),
        _ => {
            let collapsed: String = lower.split_whitespace().collect();
            let has_resolution_unit = collapsed.ends_with("dpi")
                || collapsed.ends_with("dpcm")
                || collapsed.ends_with("dppx")
                || (collapsed.ends_with('x') && !collapsed.ends_with("dppx"));

            let has_digit = collapsed.chars().any(|c| c.is_ascii_digit());
            if has_resolution_unit && has_digit {
                Some(token.to_string())
            } else {
                None
            }
        },
    }
}

fn translate_prince_event_scripts(raw_value: &str) -> Option<String> {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("none") {
        return Some("none".to_string());
    }

    let mut input = ParserInput::new(trimmed);
    let mut parser = Parser::new(&mut input);

    let mut out_specs: Vec<String> = Vec::new();
    loop {
        parser.skip_whitespace();
        let event_ident = match parser.next() {
            Ok(Token::Ident(ident)) => ident.as_ref().to_ascii_lowercase(),

            _ => return None,
        };
        let event_short = match event_ident.as_str() {
            "will-close" => "wc",
            "will-save" => "ws",
            "did-save" => "ds",
            "will-print" => "wp",
            "did-print" => "dp",
            _ => return None,
        };

        let script = match parser.next() {
            Ok(Token::QuotedString(s)) => s.as_ref().to_string(),
            _ => return None,
        };

        let mut escaped = String::with_capacity(script.len() + 2);
        escaped.push('"');
        for ch in script.chars() {
            if ch == char::from(92) {
                escaped.push(char::from(92));
                escaped.push(char::from(92));
            } else if ch == char::from(34) {
                escaped.push(char::from(92));
                escaped.push(char::from(34));
            } else if ch == char::from(10) {
                escaped.push(char::from(92));
                escaped.push_str("A ");
            } else if ch == char::from(13) {
                escaped.push(char::from(92));
                escaped.push_str("D ");
            } else if ch == char::from(12) {
                escaped.push(char::from(92));
                escaped.push_str("C ");
            } else {
                escaped.push(ch);
            }
        }
        escaped.push('"');

        out_specs.push(format!("{event_short}({escaped})"));

        parser.skip_whitespace();
        match parser.next() {
            Ok(Token::Comma) => continue,
            Err(_) => break,
            _ => return None,
        }
    }

    if out_specs.is_empty() {
        return None;
    }
    Some(out_specs.join(", "))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrinceFloatReferenceComponent {
    Column,
    Page,
    Unsupported,
}

impl PrinceFloatReferenceComponent {
    fn parse(token: &str) -> Option<Self> {
        match token {
            "column" => Some(Self::Column),
            "page" => Some(Self::Page),
            "sidenote" | "leftnote" | "rightnote" | "insidenote" | "outsidenote" | "wide"
            | "wide-left" | "wide-right" | "wide-inside" | "wide-outside" => {
                Some(Self::Unsupported)
            },
            _ => None,
        }
    }

    const fn native(self) -> Option<PrinceNativeFloatReference> {
        match self {
            Self::Column => Some(PrinceNativeFloatReference::Column),
            Self::Page => Some(PrinceNativeFloatReference::Page),
            Self::Unsupported => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrinceFloatPlacementComponent {
    None,
    Left,
    Right,
    Inside,
    Outside,
    Top,
    Bottom,
    TopBottom,
    Footnote,
    InlineFootnote,
    Unsupported,
}

impl PrinceFloatPlacementComponent {
    fn parse(token: &str) -> Option<Self> {
        match token {
            "none" => Some(Self::None),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "inside" => Some(Self::Inside),
            "outside" => Some(Self::Outside),
            "top" => Some(Self::Top),
            "bottom" => Some(Self::Bottom),
            "top-bottom" => Some(Self::TopBottom),
            "footnote" => Some(Self::Footnote),
            "inline-footnote" => Some(Self::InlineFootnote),
            "snap" | "align-top" | "align-bottom" => Some(Self::Unsupported),
            _ => None,
        }
    }

    const fn native(self) -> Option<PrinceNativeFloatPlacement> {
        match self {
            Self::None => Some(PrinceNativeFloatPlacement::None),
            Self::Left => Some(PrinceNativeFloatPlacement::Left),
            Self::Right => Some(PrinceNativeFloatPlacement::Right),
            Self::Inside => Some(PrinceNativeFloatPlacement::Inside),
            Self::Outside => Some(PrinceNativeFloatPlacement::Outside),
            Self::Top => Some(PrinceNativeFloatPlacement::Top),
            Self::Bottom => Some(PrinceNativeFloatPlacement::Bottom),
            Self::TopBottom => Some(PrinceNativeFloatPlacement::TopUnlessRoom),
            Self::Footnote => Some(PrinceNativeFloatPlacement::Footnote),
            Self::InlineFootnote => Some(PrinceNativeFloatPlacement::InlineFootnote),
            Self::Unsupported => None,
        }
    }

    const fn needs_prince_compat(self) -> bool {
        matches!(
            self,
            Self::Top | Self::Bottom | Self::TopBottom | Self::InlineFootnote | Self::Unsupported
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrinceFloatModifierComponent {
    Normal,
    UnlessFit,
}

impl PrinceFloatModifierComponent {
    fn parse(token: &str) -> Option<Self> {
        match token {
            "normal" => Some(Self::Normal),
            "unless-fit" => Some(Self::UnlessFit),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PrinceFloatShorthand {
    reference: Option<PrinceFloatReferenceComponent>,
    placement: Option<PrinceFloatPlacementComponent>,
    modifier: Option<PrinceFloatModifierComponent>,
}

impl PrinceFloatShorthand {
    fn parse(raw_value: &str) -> Option<Self> {
        let trimmed = raw_value.trim();
        if trimmed.is_empty() {
            return None;
        }

        let mut parsed = Self {
            reference: None,
            placement: None,
            modifier: None,
        };
        for token in trimmed.split_ascii_whitespace() {
            let lower = token.to_ascii_lowercase();
            if let Some(reference) = PrinceFloatReferenceComponent::parse(&lower) {
                if parsed.reference.replace(reference).is_some() {
                    return None;
                }
            } else if let Some(placement) = PrinceFloatPlacementComponent::parse(&lower) {
                if parsed.placement.replace(placement).is_some() {
                    return None;
                }
            } else if let Some(modifier) = PrinceFloatModifierComponent::parse(&lower) {
                if parsed.modifier.replace(modifier).is_some() {
                    return None;
                }
            } else {
                return None;
            }
        }
        Some(parsed)
    }

    const fn bare_spelling_needs_compat(self) -> bool {
        self.reference.is_some()
            || self.modifier.is_some()
            || match self.placement {
                Some(placement) => placement.needs_prince_compat(),
                None => false,
            }
    }

    fn expand(self) -> Option<PrinceFloatLonghands> {
        if self.modifier.is_some() {
            return None;
        }
        let reference = match self.reference {
            Some(reference) => Some(reference.native()?),
            None => None,
        };
        let mut placement = match self.placement {
            Some(placement) => Some(placement.native()?),
            None => None,
        };
        if reference.is_some() && placement.is_none() {
            placement = Some(PrinceNativeFloatPlacement::TopUnlessRoom);
        }
        (reference.is_some() || placement.is_some()).then_some(PrinceFloatLonghands {
            reference,
            placement,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrinceNativeFloatReference {
    Column,
    Page,
}

impl PrinceNativeFloatReference {
    const fn css(self) -> &'static str {
        match self {
            Self::Column => "column",
            Self::Page => "page",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrinceNativeFloatPlacement {
    None,
    Left,
    Right,
    Inside,
    Outside,
    Top,
    Bottom,
    TopUnlessRoom,
    Footnote,
    InlineFootnote,
}

impl PrinceNativeFloatPlacement {
    const fn css(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Left => "left",
            Self::Right => "right",
            Self::Inside => "inside",
            Self::Outside => "outside",
            Self::Top => "-bd-prince-top",
            Self::Bottom => "-bd-prince-bottom",
            Self::TopUnlessRoom => "-bd-prince-top-unless-room",
            Self::Footnote | Self::InlineFootnote => "footnote",
        }
    }

    /// The `footnote-display` that Prince gives the placement.
    const fn footnote_display(self) -> Option<&'static str> {
        match self {
            Self::InlineFootnote => Some("inline"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PrinceFloatLonghands {
    reference: Option<PrinceNativeFloatReference>,
    placement: Option<PrinceNativeFloatPlacement>,
}

impl PrinceFloatLonghands {
    fn into_translated(self) -> Translated {
        let reference = self
            .reference
            .map(|reference| ("float-reference", reference.css().to_string()));
        let placement = self.placement.into_iter().flat_map(|placement| {
            std::iter::once(("float", placement.css().to_string())).chain(
                placement
                    .footnote_display()
                    .map(|display| ("footnote-display", display.to_string())),
            )
        });
        let mut natives: Vec<_> = reference.into_iter().chain(placement).collect();
        match natives.len() {
            0 => Translated::ValueDropped,
            1 => {
                let (native_property, native_value) = natives.remove(0);
                Translated::Native {
                    native_property,
                    native_value,
                }
            },
            _ => Translated::Natives(natives),
        }
    }
}

fn translate_prince_float_shorthand(raw_value: &str) -> Translated {
    PrinceFloatShorthand::parse(raw_value)
        .and_then(PrinceFloatShorthand::expand)
        .map_or(
            Translated::ValueDropped,
            PrinceFloatLonghands::into_translated,
        )
}

const PDFREACTOR_OVERSIZE_PAPER_SIZES_MM: [(&str, u32, u32); 26] = [
    ("a0", 841, 1189),
    ("a1", 594, 841),
    ("a2", 420, 594),
    ("a6", 105, 148),
    ("a7", 74, 105),
    ("a8", 52, 74),
    ("a9", 37, 52),
    ("a10", 26, 37),
    ("ra0", 860, 1220),
    ("ra1", 610, 860),
    ("ra2", 430, 610),
    ("ra3", 305, 430),
    ("ra4", 215, 305),
    ("ra5", 152, 215),
    ("ra6", 107, 152),
    ("ra7", 76, 107),
    ("ra8", 53, 76),
    ("sra0", 900, 1280),
    ("sra1", 640, 900),
    ("sra2", 450, 640),
    ("sra3", 320, 450),
    ("sra4", 225, 320),
    ("sra5", 160, 225),
    ("sra6", 112, 160),
    ("sra7", 80, 112),
    ("sra8", 56, 80),
];

fn resolve_pdfreactor_oversize_paper_name(value: &str) -> String {
    let mut paper: Option<(u32, u32)> = None;
    let mut landscape = false;
    for token in value.split_whitespace() {
        if token.eq_ignore_ascii_case("landscape") {
            landscape = true;
        } else if token.eq_ignore_ascii_case("portrait") {
        } else if let Some(&(_, width, height)) = PDFREACTOR_OVERSIZE_PAPER_SIZES_MM
            .iter()
            .find(|(name, _, _)| token.eq_ignore_ascii_case(name))
        {
            if paper.is_some() {
                return value.to_string();
            }
            paper = Some((width, height));
        } else {
            return value.to_string();
        }
    }
    let Some((width, height)) = paper else {
        return value.to_string();
    };
    let (width, height) = if landscape {
        (height, width)
    } else {
        (width, height)
    };
    format!("{width}mm {height}mm")
}

pub(crate) fn inline_vendor_declarations(
    property: &str,
    value: &str,
    priority: crate::declaration_parser::CssomDeclarationPriority,
    base_url: &std::sync::Arc<str>,
) -> Option<Vec<stylo_cssom_model::SpecifiedDeclaration>> {
    required_compat_for(property)?;
    let pairs = match translate_property(property, value) {
        Translated::Native {
            native_property,
            native_value,
        } => {
            vec![(native_property, native_value)]
        },
        Translated::Natives(pairs) => pairs,
        Translated::Satisfied | Translated::ValueDropped | Translated::PropertyDropped => {
            return None;
        },
    };
    let declarations = pairs
        .into_iter()
        .map(|(property, value)| {
            crate::declaration_parser::parse_inline_style_property_declarations(
                property,
                &value,
                priority,
                base_url,
                selectors::matching::QuirksMode::NoQuirks,
            )
        })
        .collect::<Option<Vec<_>>>()?;
    let declarations = declarations.into_iter().flatten().collect::<Vec<_>>();
    (!declarations.is_empty()).then_some(declarations)
}

fn translate_property(lower_property: &str, raw_value: &str) -> Translated {
    let canonical = prince_canonical_property(lower_property);
    let lower_property = &*canonical;
    match lower_property {
        "-ro-height" => Translated::Natives(vec![
            ("height", raw_value.trim().to_string()),
            ("--__bd-form-control-height", raw_value.trim().to_string()),
        ]),
        "-ro-block-size" => Translated::Native {
            native_property: "block-size",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-source" => Translated::Native {
            native_property: "-bd-source",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-source-page" => Translated::Native {
            native_property: "-bd-source-page",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-source-area" => Translated::Native {
            native_property: "-bd-source-area",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-conformance" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped: Option<&str> = match v.as_str() {
                "none" => Some("none"),
                "pdf/a-1a" => Some("a1a"),
                "pdf/a-1b" => Some("a1b"),
                "pdf/a-2a" => Some("a2a"),
                "pdf/a-2b" => Some("a2b"),
                "pdf/a-2u" => Some("a2u"),
                "pdf/a-3a" => Some("a3a"),
                "pdf/a-3b" => Some("a3b"),
                "pdf/a-3u" => Some("a3u"),
                "pdf/a-4" => Some("a4"),
                "pdf/a-4e" => Some("a4e"),
                "pdf/a-4f" => Some("a4f"),
                "pdf/ua-1" => Some("ua1"),
                "pdf/ua-2" => Some("ua2"),
                "pdf/x-1a:2001" | "pdf/x-1a-2001" => Some("pdf-x-1a-2001"),
                "pdf/x-1a:2003" | "pdf/x-1a-2003" => Some("pdf-x-1a-2003"),
                "pdf/x-3:2002" | "pdf/x-3-2002" => Some("pdf-x-3-2002"),
                "pdf/x-3:2003" | "pdf/x-3-2003" => Some("pdf-x-3-2003"),
                "pdf/x-4" => Some("pdf-x-4"),
                "pdf/x-4p" => Some("pdf-x-4p"),
                "pdf/x-6" => Some("pdf-x-6"),
                "pdf/x-6p" => Some("pdf-x-6p"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-conformance",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-ro-pdf-format" => {
            let v = raw_value.trim().to_ascii_lowercase();
            match v.as_str() {
                "none" | "pdf" => Translated::Native {
                    native_property: "-bd-pdf-format",
                    native_value: v,
                },
                _ => Translated::ValueDropped,
            }
        },

        "-prince-pdf-page-layout" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "single-page" => Some("single-page"),
                "one-column" => Some("one-column"),
                "two-column-left" => Some("two-column-left"),
                "two-column-right" => Some("two-column-right"),
                "two-page-left" => Some("two-page-left"),
                "two-page-right" => Some("two-page-right"),

                "two-page" | "two-column" => None,
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-viewer-page-layout",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },
        "-prince-pdf-page-mode" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "show-attachments" => Some("attachments"),
                "show-bookmarks" => Some("outlines"),
                "fullscreen" => Some("full-screen"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-viewer-page-mode",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-prince-pdf-display-doc-title" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "true" => Some("yes"),
                "false" => Some("no"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-viewer-display-doc-title",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-prince-pdf-duplex" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "simplex" => Some("simplex"),
                "duplex-flip-short-edge" => Some("duplex-flip-short-edge"),
                "duplex-flip-long-edge" => Some("duplex-flip-long-edge"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-viewer-duplex",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-prince-pdf-paper-tray" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "pick-tray-by-pdf-size" => Some("yes"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-viewer-pick-tray-by-pdf-size",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-prince-pdf-print-scaling" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "none" => Some("none"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-viewer-print-scaling",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-prince-pdf-annotation-type" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "none" => Some("none"),
                "text" => Some("note"),
                "highlight" => Some("highlight"),
                "underline" => Some("underline"),
                "wavy" => Some("squiggly"),
                "line-through" => Some("strikeout"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-comment",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },
        "-prince-pdf-annotation-color" => Translated::Native {
            native_property: "-bd-pdf-comment-colour",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-annotation-contents" => Translated::Native {
            native_property: "-bd-pdf-comment-contents",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-annotation-title" => Translated::Native {
            native_property: "-bd-pdf-comment-title",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-annotation-icon" => Translated::Native {
            native_property: "-bd-pdf-comment-icon",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-pdf-annotation-author" => Translated::Native {
            native_property: "-bd-pdf-comment-author",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-annotation-createdate" => Translated::Native {
            native_property: "-bd-pdf-comment-createdate",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-annotation-modifydate" => Translated::Native {
            native_property: "-bd-pdf-comment-modifydate",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-annotation-position" => Translated::Native {
            native_property: "-bd-pdf-comment-position",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-comment-style" => {
            let value = raw_value.trim();
            let keyword = value.to_ascii_lowercase();
            let admitted = matches!(
                keyword.as_str(),
                "note" | "invisible" | "highlight" | "underline" | "strikeout" | "squiggly"
            ) || crate::declaration_parser::parse_inline_style_block(
                &format!("-bd-pdf-comment:{value}"),
                selectors::matching::QuirksMode::NoQuirks,
            )
            .as_typed()
            .declarations()
            .iter()
            .any(|declaration| {
                matches!(
                    declaration,
                    style::properties::PropertyDeclaration::WithVariables(_)
                        | style::properties::PropertyDeclaration::CSSWideKeyword(_)
                )
            });
            if admitted {
                Translated::Native {
                    native_property: "-bd-pdf-comment",
                    native_value: value.to_string(),
                }
            } else {
                Translated::ValueDropped
            }
        },

        "-ro-comment-color" => Translated::Native {
            native_property: "-bd-pdf-comment-colour",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-comment-content" => {
            let v = raw_value.trim();
            if v.eq_ignore_ascii_case("none") {
                Translated::Native {
                    native_property: "-bd-pdf-comment-contents",
                    native_value: "none".to_string(),
                }
            } else {
                Translated::Native {
                    native_property: "-bd-pdf-comment-contents",
                    native_value: v.to_string(),
                }
            }
        },

        "-ro-comment-start" => Translated::Native {
            native_property: "-bd-pdf-comment-start",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-comment-end" => Translated::Native {
            native_property: "-bd-pdf-comment-end",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-comment-title" => {
            let v = raw_value.trim();
            if v.eq_ignore_ascii_case("none") {
                Translated::Native {
                    native_property: "-bd-pdf-comment-title",
                    native_value: "none".to_string(),
                }
            } else {
                Translated::Native {
                    native_property: "-bd-pdf-comment-title",
                    native_value: v.to_string(),
                }
            }
        },

        "-ro-comment-date" => Translated::Native {
            native_property: "-bd-pdf-comment-date",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-comment-dateformat" => Translated::Native {
            native_property: "-bd-pdf-comment-date-format",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-comment-author" => Translated::Native {
            native_property: "-bd-pdf-comment-author",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-comment-subject" => Translated::Native {
            native_property: "-bd-pdf-comment-subject",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-comment-statemodel" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "marked" => Some("marked"),
                "review" => Some("review"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-comment-state-model",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-ro-comment-position" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "page-left" => Some("page-left"),
                "page-right" => Some("page-right"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-comment-position",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-ro-comment-state" => {
            let v = raw_value.trim().to_ascii_lowercase();
            match v.as_str() {
                "open" => Translated::Native {
                    native_property: "-bd-pdf-comment-open",
                    native_value: "open".to_string(),
                },
                "closed" => Translated::Native {
                    native_property: "-bd-pdf-comment-open",
                    native_value: "closed".to_string(),
                },
                "marked" | "unmarked" | "accepted" | "rejected" | "cancelled" | "completed"
                | "none" => Translated::Native {
                    native_property: "-bd-pdf-comment-state",
                    native_value: v,
                },
                _ => Translated::ValueDropped,
            }
        },

        "-ro-comment-start" | "-ro-comment-end" => Translated::PropertyDropped,

        "-prince-tooltip" => {
            let v = raw_value.trim();
            let lower = v.to_ascii_lowercase();
            if lower == "none" {
                Translated::Native {
                    native_property: "-bd-pdf-tooltip",
                    native_value: "none".to_string(),
                }
            } else if lower == "normal" {
                Translated::Native {
                    native_property: "-bd-pdf-tooltip",
                    native_value: "auto".to_string(),
                }
            } else if lower == "transparent" || v.contains('(') {
                Translated::ValueDropped
            } else {
                Translated::Native {
                    native_property: "-bd-pdf-tooltip",
                    native_value: v.to_string(),
                }
            }
        },

        "-ro-pdf-tag-type" => match map_ro_pdf_tag_type(raw_value.trim()) {
            Some(native) => Translated::Native {
                native_property: "-bd-pdf-tag",
                native_value: native,
            },
            None => Translated::ValueDropped,
        },
        "-prince-pdf-tag-type" => match map_prince_pdf_tag_type(raw_value.trim()) {
            Some(native) => Translated::Native {
                native_property: "-bd-pdf-tag",
                native_value: native,
            },
            None => Translated::ValueDropped,
        },

        "-prince-pdf-profile" => match map_prince_pdf_profile(raw_value.trim()) {
            Some(native) => Translated::Native {
                native_property: "-bd-pdf-conformance",
                native_value: native,
            },
            None => Translated::ValueDropped,
        },
        "-prince-pdf-output-intent" => Translated::Native {
            native_property: "-bd-pdf-output-intent",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-color-conversion" => Translated::Native {
            native_property: "-bd-pdf-colour-conversion",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-color-options" => Translated::Native {
            native_property: "-bd-pdf-colour-options",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-fallback-cmyk-profile" => Translated::Native {
            native_property: "-bd-pdf-fallback-cmyk-profile",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-filter-resolution" => Translated::Native {
            native_property: "-bd-filter-resolution",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-tagged" => Translated::Native {
            native_property: "-bd-pdf-tagged",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-role-map" => Translated::Native {
            native_property: "-bd-pdf-role-map",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-xmp" => Translated::Native {
            native_property: "-bd-pdf-xmp",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-pdf-script" => Translated::Native {
            native_property: "-bd-pdf-script",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-pdf-event-scripts" => match translate_prince_event_scripts(raw_value) {
            Some(translated) => Translated::Native {
                native_property: "-bd-pdf-event-scripts",
                native_value: translated,
            },
            None => Translated::ValueDropped,
        },

        "-prince-pdf-page-colorspace" => Translated::Native {
            native_property: "-bd-pdf-page-colourspace",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-overprint" => Translated::Native {
            native_property: "-bd-pdf-overprint",
            native_value: match raw_value.trim() {
                "mode1" | "mode0" | "preserve" => "preserve",
                "none" => "none",

                _ => "auto",
            }
            .to_string(),
        },

        "-ro-pdf-overprint-content" => Translated::Native {
            native_property: "-bd-pdf-overprint-content",
            native_value: match raw_value.trim() {
                "mode1" | "mode0" | "preserve" => "preserve",
                "none" => "none",

                _ => "auto",
            }
            .to_string(),
        },

        "-ro-media-size" => Translated::Native {
            native_property: "-bd-pdf-media-size",
            native_value: resolve_pdfreactor_oversize_paper_name(raw_value.trim()),
        },
        "-ro-crop-size" => {
            let trimmed = raw_value.trim();
            let lower = trimmed.to_ascii_lowercase();
            match lower.as_str() {
                "trim" | "bleed" | "art" | "media" | "crop" => Translated::Native {
                    native_property: "-bd-pdf-page-clip",
                    native_value: lower,
                },
                _ => Translated::Native {
                    native_property: "-bd-pdf-crop-size",
                    native_value: trimmed.to_string(),
                },
            }
        },
        "-ro-art-size" => Translated::Native {
            native_property: "-bd-pdf-art-size",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-page-clip" => Translated::Native {
            native_property: "-bd-pdf-page-clip",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-crop-mark-length" => Translated::Native {
            native_property: "-bd-page-crop-mark-length",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-crop-mark-offset" => Translated::Native {
            native_property: "-bd-page-crop-mark-offset",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-bleed-width" => Translated::Native {
            native_property: "bleed",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-pdf-bookmark-level" => Translated::Native {
            native_property: "bookmark-level",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-bleed-mark-length" => Translated::Native {
            native_property: "-bd-page-bleed-mark-length",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-bleed-mark-offset" => Translated::Native {
            native_property: "-bd-page-bleed-mark-offset",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-registration-mark-offset" => Translated::Native {
            native_property: "-bd-page-registration-mark-offset",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-registration-mark-size" => Translated::Native {
            native_property: "-bd-page-registration-mark-size",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-marks-color" => Translated::Natives(vec![
            ("-bd-pdf-mark-crop-color", raw_value.trim().to_string()),
            ("-bd-pdf-mark-bleed-color", raw_value.trim().to_string()),
        ]),
        "-ro-marks-offset" | "-prince-mark-offset" => Translated::Native {
            native_property: "-bd-page-marks-offset",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-marks-width" | "-prince-mark-width" => Translated::Native {
            native_property: "-bd-page-marks-width",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-mark-length" => Translated::Native {
            native_property: "-bd-page-crop-mark-length",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-image-recompression" => {
            let v = raw_value.trim();
            let lower = v.to_ascii_lowercase();
            let mapped = if lower == "lossy" {
                "75".to_string()
            } else {
                v.to_string()
            };
            Translated::Native {
                native_property: "-bd-image-recompression",
                native_value: mapped,
            }
        },

        "-ro-image-interactivity" => Translated::Native {
            native_property: "-bd-image-interactivity",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-image-orientation" => Translated::Native {
            native_property: "-bd-image-orientation",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-image-resampling" => {
            let v = raw_value.trim().to_ascii_lowercase();
            match v.as_str() {
                "low" => Translated::Native {
                    native_property: "-bd-image-resampling",
                    native_value: "nearest".to_string(),
                },
                "medium" => Translated::Native {
                    native_property: "-bd-image-resampling",
                    native_value: "linear".to_string(),
                },
                "high" => Translated::Native {
                    native_property: "-bd-image-resampling",
                    native_value: "cubic".to_string(),
                },
                "auto" | "none" | "nearest" | "linear" | "cubic" => Translated::Native {
                    native_property: "-bd-image-resampling",
                    native_value: v,
                },
                _ => Translated::ValueDropped,
            }
        },
        "-ro-image-resolution" | "-prince-image-resolution" => Translated::Native {
            native_property: "-bd-image-resolution",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-background-image-resolution" | "background-image-resolution" => {
            translate_prince_background_image_resolution(raw_value)
        },
        "-prince-image-magic" => Translated::Native {
            native_property: "-bd-image-magic",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-image-clip-path" => Translated::Native {
            native_property: "-bd-image-clip-path",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-page-rotation" => Translated::Native {
            native_property: "-bd-pdf-page-rotation",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-rotate-body" => Translated::Native {
            native_property: "-bd-rotate-body",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-text-rendering" => Translated::Native {
            native_property: "-bd-pdf-text-rendering",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-paint-reordering" => Translated::Native {
            native_property: "-bd-paint-reordering",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-font-embedding-type" => Translated::Native {
            native_property: "-bd-font-embedding-type",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-glyph-layout-mode" => {
            let v = raw_value.trim();
            let lower = v.to_ascii_lowercase();
            let mapped = match lower.as_str() {
                "latin" => "metric",
                "cjk" => "optical",
                "balanced" => "auto",

                _ => v,
            };
            Translated::Native {
                native_property: "-bd-glyph-layout-mode",
                native_value: mapped.to_string(),
            }
        },
        "-ro-rasterization" => Translated::Native {
            native_property: "-bd-rasterization",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-rasterization-max-size" => Translated::Native {
            native_property: "-bd-rasterization-max-size",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-rasterization-supersampling" => Translated::Native {
            native_property: "-bd-rasterization-supersampling",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-pdf-shape-optimization" => Translated::Native {
            native_property: "-bd-pdf-shape-optimization",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-passdown-styles" => Translated::Native {
            native_property: "-bd-pdf-passdown-styles",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-bookmarks-enabled" => {
            let native_value = match raw_value.trim().to_ascii_lowercase().as_str() {
                "false" => "none".to_string(),
                "true" => "auto".to_string(),
                other => other.to_string(),
            };
            Translated::Native {
                native_property: "-bd-pdf-bookmarks-enabled",
                native_value,
            }
        },

        "text-overline" | "-prince-text-overline" => Translated::Native {
            native_property: "-bd-text-overline",
            native_value: raw_value.trim().to_string(),
        },
        "text-overline-color" | "-prince-text-overline-color" => Translated::Native {
            native_property: "-bd-text-overline-color",
            native_value: raw_value.trim().to_string(),
        },
        "text-overline-style" | "-prince-text-overline-style" => Translated::Native {
            native_property: "-bd-text-overline-style",
            native_value: raw_value.trim().to_string(),
        },
        "text-underline" | "-prince-text-underline" => Translated::Native {
            native_property: "-bd-text-underline",
            native_value: raw_value.trim().to_string(),
        },
        "text-underline-color" | "-prince-text-underline-color" => Translated::Native {
            native_property: "-bd-text-underline-color",
            native_value: raw_value.trim().to_string(),
        },
        "text-underline-style" | "-prince-text-underline-style" => Translated::Native {
            native_property: "-bd-text-underline-style",
            native_value: raw_value.trim().to_string(),
        },
        "text-line-through" | "-prince-text-line-through" => Translated::Native {
            native_property: "-bd-text-linethrough",
            native_value: raw_value.trim().to_string(),
        },
        "text-line-through-color" | "-prince-text-line-through-color" => Translated::Native {
            native_property: "-bd-text-linethrough-color",
            native_value: raw_value.trim().to_string(),
        },
        "text-line-through-style" | "-prince-text-line-through-style" => Translated::Native {
            native_property: "-bd-text-linethrough-style",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-tab-size" | "-ro-tab-size" => translate_tab_size_extension(raw_value),

        "text-justify-ext" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let native_value = match v.as_str() {
                "auto" => "auto",
                "none" => "none",
                "inter-word" => "inter-word",
                "inter-character" | "distribute" => "inter-character",
                "prince-cjk" => "-bd-cjk",
                _ => return Translated::ValueDropped,
            };
            Translated::Native {
                native_property: "text-justify",
                native_value: native_value.to_string(),
            }
        },

        "-prince-lang" => Translated::Native {
            native_property: "-bd-lang",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-shrink-to-fit" => Translated::Native {
            native_property: "-bd-shrink-to-fit",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-table-column-span" => Translated::Native {
            native_property: "-bd-table-column-span",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-table-row-span" | "-ro-rowspan" => Translated::Native {
            native_property: "-bd-table-row-span",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-caption-page" | "caption-page" => Translated::Native {
            native_property: "-bd-caption-page",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-border-clip" => {
            let v = raw_value.trim().to_ascii_lowercase();
            match v.as_str() {
                "square" | "round" | "bevel" => Translated::Native {
                    native_property: "-bd-border-clip",
                    native_value: v,
                },
                _ => Translated::ValueDropped,
            }
        },
        "-ro-target-candidate" => Translated::Native {
            native_property: "-bd-target-candidate",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-truncate-margin-after-break" => Translated::Native {
            native_property: "-bd-truncate-margin-after-break",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-listitem-value" => Translated::Native {
            native_property: "-bd-listitem-value",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-counter-set" => Translated::Native {
            native_property: "counter-set",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-column-clip" => Translated::Native {
            native_property: "-bd-column-clip",
            native_value: match raw_value.trim().to_ascii_lowercase().as_str() {
                "none" => "normal".to_string(),
                "auto" => "clip".to_string(),
                other => other.to_string(),
            },
        },

        "-ro-overflow-clip-margin" => Translated::Native {
            native_property: "overflow-clip-margin",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-replacedelement" => match raw_value.trim().to_ascii_lowercase().as_str() {
            "barcode" => Translated::Native {
                native_property: "-bd-replacedelement",
                native_value: "image".to_string(),
            },
            "qrcode" => Translated::Natives(vec![
                ("-bd-replacedelement", "image".to_string()),
                ("-bd-barcode-type", "qr-code".to_string()),
            ]),
            other => Translated::Native {
                native_property: "-bd-replacedelement",
                native_value: other.to_string(),
            },
        },
        "-ro-scale-content" => Translated::Native {
            native_property: "-bd-scale-content",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-position-origin" => Translated::Native {
            native_property: "-bd-position-origin",
            native_value: match raw_value.trim().to_ascii_lowercase().as_str() {
                "-ro-page-box" => "-bd-page-box".to_string(),
                "-ro-bleed-box" => "-bd-bleed-box".to_string(),
                other => other.to_string(),
            },
        },
        "-ro-line-break-opportunity" => Translated::Native {
            native_property: "-bd-line-break-opportunity",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-marker-side" => Translated::Native {
            native_property: "marker-side",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-object-slice" => Translated::Native {
            native_property: "-bd-object-slice",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-flow" => Translated::Native {
            native_property: "-bd-flow",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-border-length" => Translated::Native {
            native_property: "-bd-footnote-rule-length",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-float-reference" => Translated::Native {
            native_property: "float-reference",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-float-offset" => Translated::Native {
            native_property: "float-offset",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-footnote-fragmentation" => match raw_value.trim().to_ascii_lowercase().as_str() {
            "auto" => Translated::Native {
                native_property: "-bd-footnote-fragmentation",
                native_value: "continue".to_string(),
            },
            "none" => Translated::Native {
                native_property: "-bd-footnote-fragmentation",
                native_value: "break".to_string(),
            },
            _ => Translated::ValueDropped,
        },

        "-ro-sidenote-align" => Translated::Native {
            native_property: "-bd-sidenote-align",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-sidenote-avoid" => Translated::Native {
            native_property: "-bd-sidenote-avoid",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-sidenote-offset" => Translated::Native {
            native_property: "-bd-sidenote-offset",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-line-grid" => {
            let v = raw_value.trim().to_ascii_lowercase();
            if v == "create" {
                Translated::Natives(vec![
                    ("-bd-line-grid", v),
                    ("-bd-baseline-grid", "auto".to_string()),
                ])
            } else {
                Translated::Native {
                    native_property: "-bd-line-grid",
                    native_value: v,
                }
            }
        },
        "-ro-line-snap" => Translated::Native {
            native_property: "-bd-line-snap",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-baseline-grid" => Translated::Native {
            native_property: "-bd-baseline-grid",
            native_value: raw_value.trim().to_string(),
        },
        "line-stacking-strategy" | "-prince-line-stacking-strategy" => Translated::Native {
            native_property: "-bd-line-stacking-strategy",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-pdf-attachment-description" => Translated::Native {
            native_property: "-bd-pdf-attachment-description",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-attachment-location" => {
            let trimmed = raw_value.trim().to_ascii_lowercase();
            match trimmed.as_str() {
                "before" | "after" => Translated::Native {
                    native_property: "-bd-pdf-attachment-order",
                    native_value: trimmed,
                },
                _ => Translated::Native {
                    native_property: "-bd-pdf-attachment-location",
                    native_value: trimmed,
                },
            }
        },
        "-ro-pdf-attachment-mime-type" => Translated::Native {
            native_property: "-bd-pdf-attachment-mime-type",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-pdf-attachment-name" => Translated::Native {
            native_property: "-bd-pdf-attachment-name",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-pdf-attachment-url" => Translated::Native {
            native_property: "-bd-pdf-attachment-url",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-destination" => Translated::Native {
            native_property: "-bd-pdf-destination",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-pdf-page-label" | "-bfo-page-label" | "-ro-pdf-page-label" => Translated::Native {
            native_property: "-bd-pdf-page-label",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-anchor" => Translated::Native {
            native_property: "-bd-anchor",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-destination-area" => Translated::Native {
            native_property: "-bd-destination-area",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-prince-bookmark-target" | "-bfo-bookmark-target" => Translated::Native {
            native_property: "bookmark-target",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-bookmark-label" => Translated::Native {
            native_property: "bookmark-label",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-bookmark-level" => Translated::Native {
            native_property: "bookmark-level",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-bookmark-state" => Translated::Native {
            native_property: "bookmark-state",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-prince-hyphens" => Translated::Native {
            native_property: "hyphens",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-hyphenate-character" => Translated::Native {
            native_property: "hyphenate-character",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-hyphenate-before" | "-prince-hyphenate-after" => {
            let trimmed = raw_value.trim();
            if trimmed
                .parse::<i32>()
                .ok()
                .is_none_or(|minimum| minimum < 2)
            {
                return Translated::ValueDropped;
            }
            Translated::Native {
                native_property: if lower_property.ends_with("before") {
                    "hyphenate-before"
                } else {
                    "hyphenate-after"
                },
                native_value: trimmed.to_string(),
            }
        },

        "-prince-text-justify" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let native_value = match v.as_str() {
                "auto" => "auto",
                "prince-cjk" => "-bd-cjk",
                _ => return Translated::ValueDropped,
            };
            Translated::Native {
                native_property: "text-justify",
                native_value: native_value.to_string(),
            }
        },

        "-prince-clear" => {
            let v = raw_value.trim().to_ascii_lowercase();
            match v.as_str() {
                "none" | "left" | "right" | "both" => Translated::Native {
                    native_property: "clear",
                    native_value: v,
                },
                "inside" | "outside" | "column" | "page" | "end" => Translated::ValueDropped,
                _ => Translated::ValueDropped,
            }
        },

        "-prince-trim" => Translated::Native {
            native_property: "-bd-prince-trim",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-footnote-policy" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "auto" => Some("auto"),
                "keep-with-line" => Some("line"),
                "keep-with-block" => Some("block"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "footnote-policy",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-prince-pdf-form" => {
            let v = raw_value.trim().to_ascii_lowercase();
            let mapped = match v.as_str() {
                "enable" => Some("pdf"),
                "disable" | "auto" => Some("none"),
                _ => None,
            };
            match mapped {
                Some(native) => Translated::Native {
                    native_property: "-bd-pdf-format",
                    native_value: native.to_string(),
                },
                None => Translated::ValueDropped,
            }
        },

        "-prince-pdf-open-action" => {
            let trimmed = raw_value.trim();
            if trimmed.eq_ignore_ascii_case("none") {
                return Translated::Native {
                    native_property: "-bd-initial-zoom",
                    native_value: "auto".to_string(),
                };
            }

            let mut tokens: Vec<&str> = Vec::new();
            let bytes = trimmed.as_bytes();
            let mut depth: i32 = 0;
            let mut start = 0usize;
            let mut i = 0usize;
            while i < bytes.len() {
                let b = bytes[i];
                if b == b'(' {
                    depth += 1;
                } else if b == b')' {
                    depth -= 1;
                } else if depth == 0 && b.is_ascii_whitespace() {
                    if start < i {
                        tokens.push(&trimmed[start..i]);
                    }
                    start = i + 1;
                }
                i += 1;
            }
            if start < bytes.len() {
                tokens.push(&trimmed[start..bytes.len()]);
            }
            if tokens.len() != 1 {
                return Translated::ValueDropped;
            }
            let token = tokens[0];

            let lower = token.to_ascii_lowercase();
            let Some(rest) = lower.strip_prefix("zoom(") else {
                return Translated::ValueDropped;
            };
            let Some(arg) = rest.strip_suffix(')') else {
                return Translated::ValueDropped;
            };
            let arg = arg.trim();
            let native_value = if let Some(num) = arg.strip_suffix('%') {
                if num.is_empty() || num.parse::<f32>().is_err() {
                    return Translated::ValueDropped;
                }
                arg.to_string()
            } else {
                match arg {
                    "fit-page" => "fit-page".to_string(),
                    "fit-width" => "fit-page-width".to_string(),
                    "fit-height" => "fit-page-height".to_string(),
                    _ => return Translated::ValueDropped,
                }
            };
            Translated::Native {
                native_property: "-bd-initial-zoom",
                native_value,
            }
        },
        "-prince-pdf-link-type" => Translated::Native {
            native_property: "-bd-pdf-link-type",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-prince-pdf-tag-title" => {
            let trimmed = raw_value.trim();

            let lower = trimmed.to_ascii_lowercase();
            if lower.starts_with("attr(") {
                return Translated::ValueDropped;
            }
            Translated::Native {
                native_property: "-bd-pdf-tag-title",
                native_value: trimmed.to_string(),
            }
        },

        "-prince-expansion-text" => {
            let trimmed = raw_value.trim();
            if trimmed.is_empty() {
                return Translated::ValueDropped;
            }
            let lower = trimmed.to_ascii_lowercase();

            if lower == "auto" || lower.starts_with("attr(") {
                return Translated::ValueDropped;
            }
            Translated::Native {
                native_property: "-bd-pdf-tag-expanded",
                native_value: trimmed.to_string(),
            }
        },

        "-ro-link" | "-prince-link" => {
            let trimmed = raw_value.trim();
            let native_value = if trimmed.starts_with('"') || trimmed.starts_with('\'') {
                format!("url({trimmed})")
            } else {
                trimmed.to_string()
            };
            Translated::Native {
                native_property: "-bd-link",
                native_value,
            }
        },
        "-ro-link-area" => {
            let mapped = match raw_value.trim().to_ascii_lowercase().as_str() {
                "block" | "all" | "all-block" => "border-box".to_string(),
                "content" | "content-block" => "content-box".to_string(),
                other => other.to_string(),
            };
            Translated::Native {
                native_property: "-bd-pdf-link-area",
                native_value: mapped,
            }
        },

        "-ro-link-color"
        | "-ro-link-colour"
        | "-ro-link-border-color"
        | "-ro-link-border-colour" => Translated::Native {
            native_property: "-bd-pdf-link-border-color",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-link-border-width" => Translated::Native {
            native_property: "-bd-pdf-link-border-width",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-link-border-style" => Translated::Native {
            native_property: "-bd-pdf-link-border-style",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-text-replace" | "-prince-text-replace" => Translated::Native {
            native_property: "-bd-text-replace",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-alt-text" | "-ro-alt-text" => Translated::Native {
            native_property: "-bd-pdf-alt-text",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-tag-alt" => Translated::Native {
            native_property: "-bd-pdf-tag-alt",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-tag-actual-text" => Translated::Native {
            native_property: "-bd-pdf-tag-actual-text",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-tag-expanded" => Translated::Native {
            native_property: "-bd-pdf-tag-expanded",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-tag-header-cell-scope" => Translated::Native {
            native_property: "-bd-pdf-tag-header-cell-scope",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-pdf-tag-table-summary" => Translated::Native {
            native_property: "-bd-pdf-tag-table-summary",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-tag-form" => Translated::Native {
            native_property: "-bd-pdf-tag-form",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-pdf-tag-form-checked" => Translated::Native {
            native_property: "-bd-pdf-tag-form-checked",
            native_value: match raw_value.trim().to_ascii_lowercase().as_str() {
                "neutral" => "mixed".to_string(),
                other => other.to_string(),
            },
        },

        "-ro-pdf-tag-form-name" => {
            let trimmed = raw_value.trim();
            if trimmed.eq_ignore_ascii_case("none") {
                Translated::Native {
                    native_property: "-bd-pdf-tag-form-name",
                    native_value: "none".to_string(),
                }
            } else {
                Translated::Native {
                    native_property: "-bd-pdf-tag-form-name",
                    native_value: trimmed.to_string(),
                }
            }
        },

        "-prince-page-fill" => Translated::Native {
            native_property: "-bd-page-fill",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-change-line-breaks-for-pagination" => Translated::Native {
            native_property: "-bd-change-line-breaks-for-pagination",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-line-break-choices" => Translated::Native {
            native_property: "-bd-line-break-choices",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-forced-breaks" => Translated::Native {
            native_property: "-bd-forced-breaks",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-n-lines" => Translated::Native {
            native_property: "-bd-n-lines",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-resize-adjust" => Translated::Native {
            native_property: "-bd-resize-adjust",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-resize-options" => Translated::Native {
            native_property: "-bd-resize-options",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-spread-length-options" => Translated::Native {
            native_property: "-bd-spread-length-options",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-text-wrap" => Translated::Native {
            native_property: "-bd-text-wrap",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-wrap-inside" => Translated::Native {
            native_property: "wrap-inside",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-prince-pdf-signature" | "-prince-signature" => Translated::Native {
            native_property: "-bd-pdf-signature",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-blank-page-content" => Translated::Native {
            native_property: "-bd-blank-page-content",

            native_value: raw_value.trim().to_string(),
        },
        "-prince-keep-with-previous" => Translated::Native {
            native_property: "-bd-keep-with-previous",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-orphans-fragments" => Translated::Native {
            native_property: "-bd-orphans-fragments",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-pdf-signature" => Translated::Native {
            native_property: "-bd-pdf-signature",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-blank-page-content" => Translated::Native {
            native_property: "-bd-blank-page-content",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-keep-with-previous" => Translated::Native {
            native_property: "-bd-keep-with-previous",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-orphans-fragments" => Translated::Native {
            native_property: "-bd-orphans-fragments",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "margin-inside" | "-prince-margin-inside" => Translated::Native {
            native_property: "-bd-margin-inside",
            native_value: raw_value.trim().to_string(),
        },
        "margin-outside" | "-prince-margin-outside" => Translated::Native {
            native_property: "-bd-margin-outside",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-margin-alt" => Translated::Native {
            native_property: "-bd-margin-alt",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-page-group" => Translated::Native {
            native_property: "-bd-page-group",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-hyphenate-limit-lines"
        | "-prince-hyphenate-limit-lines"
        | "-prince-hyphenate-lines" => Translated::Native {
            native_property: "hyphenate-limit-lines",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-hyphenate-patterns" => Translated::Native {
            native_property: "-bd-hyphenate-patterns",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-hyphenate-word-length" => Translated::Native {
            native_property: "-bd-hyphenate-word-length",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-linebreak-magic" => Translated::Native {
            native_property: "-bd-linebreak-magic",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-barcode" => Translated::Native {
            native_property: "-bd-barcode",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-checkdigit-mode" => Translated::Native {
            native_property: "-bd-barcode-checkdigit-mode",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-barcode-color" | "-ro-barcode-colour" => Translated::Native {
            native_property: "-bd-barcode-colour",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-composite-content" => Translated::Native {
            native_property: "-bd-barcode-composite-content",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-composite-type" => Translated::Native {
            native_property: "-bd-barcode-composite-type",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-barcode-content" => Translated::Native {
            native_property: "-bd-barcode-content",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-ecc-level" => Translated::Native {
            native_property: "-bd-barcode-ecc-level",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-encoding" => Translated::Native {
            native_property: "-bd-barcode-encoding",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-font-family" => Translated::Native {
            native_property: "-bd-barcode-font-family",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-font-size" => Translated::Native {
            native_property: "-bd-barcode-font-size",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-human-readable-affix" => Translated::Native {
            native_property: "-bd-barcode-human-readable-affix",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-human-readable-position" => Translated::Native {
            native_property: "-bd-barcode-human-readable-position",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-barcode-letter-spacing" => Translated::Native {
            native_property: "-bd-barcode-letter-spacing",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-reader-initialization" => Translated::Native {
            native_property: "-bd-barcode-reader-initialization",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-size" => Translated::Native {
            native_property: "-bd-barcode-size",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-structured-append" => Translated::Native {
            native_property: "-bd-barcode-structured-append",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-structured-append-position" => Translated::Native {
            native_property: "-bd-barcode-structured-append-position",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-symbol-width" => Translated::Native {
            native_property: "-bd-barcode-symbol-width",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-barcode-type" => Translated::Native {
            native_property: "-bd-barcode-type",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-ro-qrcode-content" => Translated::Native {
            native_property: "-bd-barcode-content",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-qrcode-ecc-level" => Translated::Native {
            native_property: "-bd-barcode-ecc-level",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-qrcode-encoding" => Translated::Native {
            native_property: "-bd-barcode-encoding",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-qrcode-size" => Translated::Native {
            native_property: "-bd-barcode-size",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-qrcode-errorcorrectionlevel" => Translated::Native {
            native_property: "-bd-barcode-ecc-level",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-qrcode-forcedcolors" => match raw_value.trim().to_ascii_lowercase().as_str() {
            "normal" => Translated::Native {
                native_property: "-bd-barcode-colour",
                native_value: "black".to_string(),
            },
            "none" => Translated::Native {
                native_property: "-bd-barcode-colour",
                native_value: "currentColor".to_string(),
            },
            _ => Translated::ValueDropped,
        },

        "-ro-qrcode-quality" => match raw_value.trim().to_ascii_lowercase().as_str() {
            "normal" | "high" => Translated::Satisfied,
            _ => Translated::ValueDropped,
        },

        "-ro-change-bar" => Translated::Native {
            native_property: "-bd-change-bar",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-change-bar-align" => Translated::Native {
            native_property: "-bd-change-bar-align",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-change-bar-color" | "-ro-change-bar-colour" => Translated::Native {
            native_property: "-bd-change-bar-colour",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-change-bar-exclusion" => Translated::Native {
            native_property: "-bd-change-bar-exclusion",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-change-bar-name" => Translated::Native {
            native_property: "-bd-change-bar-name",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-change-bar-offset" => Translated::Native {
            native_property: "-bd-change-bar-offset",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-change-bar-width" => Translated::Native {
            native_property: "-bd-change-bar-width",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-flow-from" => Translated::Native {
            native_property: "-bd-flow-from",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-flow-into" => {
            let trimmed = raw_value.trim();
            let lower = trimmed.to_ascii_lowercase();
            let native_value =
                if lower.ends_with(" element") || lower.ends_with(" content") || lower == "none" {
                    trimmed.to_string()
                } else {
                    format!("{trimmed} element")
                };
            Translated::Native {
                native_property: "-bd-flow-into",
                native_value,
            }
        },

        "-prince-float-policy" | "float-policy" => Translated::Native {
            native_property: "-bd-float-policy",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-float-tail" | "float-tail" => Translated::Native {
            native_property: "-bd-float-tail",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-float-modifier" | "float-modifier" => Translated::Native {
            native_property: "-bd-float-modifier",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-prince-float-defer-column" | "float-defer-column" => Translated::Native {
            native_property: "-bd-float-defer-column",
            native_value: raw_value.trim().to_string(),
        },
        "-prince-float-defer-page" | "float-defer-page" => Translated::Native {
            native_property: "float-defer-page",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-float" => translate_prince_float_shorthand(raw_value),

        "-prince-float-reference" => {
            let v = raw_value.trim().to_ascii_lowercase();
            match v.as_str() {
                "inline" | "column" | "page" | "region" => Translated::Native {
                    native_property: "float-reference",
                    native_value: v,
                },
                _ => Translated::ValueDropped,
            }
        },
        "-prince-float-placement" => {
            PrinceFloatPlacementComponent::parse(&raw_value.trim().to_ascii_lowercase())
                .and_then(PrinceFloatPlacementComponent::native)
                .map_or(Translated::ValueDropped, |placement| {
                    PrinceFloatLonghands {
                        reference: None,
                        placement: Some(placement),
                    }
                    .into_translated()
                })
        },

        "-ro-colorbar-top-left" => Translated::Native {
            native_property: "-bd-page-colorbar-top-left",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-top-right" => Translated::Native {
            native_property: "-bd-page-colorbar-top-right",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-bottom-left" => Translated::Native {
            native_property: "-bd-page-colorbar-bottom-left",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-bottom-right" => Translated::Native {
            native_property: "-bd-page-colorbar-bottom-right",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-left-top" => Translated::Native {
            native_property: "-bd-page-colorbar-left-top",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-left-bottom" => Translated::Native {
            native_property: "-bd-page-colorbar-left-bottom",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-right-top" => Translated::Native {
            native_property: "-bd-page-colorbar-right-top",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-right-bottom" => Translated::Native {
            native_property: "-bd-page-colorbar-right-bottom",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-colorbar-offset" => Translated::Native {
            native_property: "-bd-page-colorbar-offset",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-marks" => Translated::Native {
            native_property: "marks",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },

        "-bfo-index" => Translated::Native {
            native_property: "-bd-index",
            native_value: raw_value.trim().to_string(),
        },
        "-bfo-pdf-tag" => Translated::Native {
            native_property: "-bd-pdf-tag",
            native_value: raw_value.trim().to_string(),
        },
        "-bfo-raster-resolution" => Translated::Native {
            native_property: "-bd-image-resolution",
            native_value: raw_value.trim().to_string(),
        },
        "-bfo-text-decoration-skip-ink-clearance" => Translated::PropertyDropped,
        "-bfo-trim" => Translated::Native {
            native_property: "-bd-pdf-crop-size",
            native_value: raw_value.trim().to_string(),
        },
        "-bfo-trim-top" | "-bfo-trim-right" | "-bfo-trim-bottom" | "-bfo-trim-left"
        | "-bfo-trim-size" => Translated::Native {
            native_property: "-bd-pdf-crop-size",
            native_value: raw_value.trim().to_string(),
        },

        "-ro-pdf-form-field-flags" => Translated::Native {
            native_property: "-bd-pdf-form-field-flags",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-pdf-form-field-maxlength" => Translated::Native {
            native_property: "-bd-pdf-form-field-maxlength",
            native_value: raw_value.trim().to_string(),
        },
        "-ro-pdf-signature-field-lock" => Translated::Native {
            native_property: "-bd-pdf-signature-field-lock",
            native_value: raw_value.trim().to_ascii_lowercase(),
        },
        "-ro-pdf-signature-field-name" => Translated::Native {
            native_property: "-bd-pdf-signature-field-name",
            native_value: raw_value.trim().to_string(),
        },

        "-prince-pdf-form-field-font-size" => Translated::Native {
            native_property: "font-size",
            native_value: raw_value.trim().to_string(),
        },

        _ => Translated::PropertyDropped,
    }
}

fn map_prince_pdf_profile(value: &str) -> Option<String> {
    let v = strip_quotes(value).to_ascii_lowercase();
    let native = match v.as_str() {
        "pdf/a-1a" | "pdfa-1a" => "a1a",
        "pdf/a-1b" | "pdfa-1b" => "a1b",
        "pdf/a-2a" | "pdfa-2a" => "a2a",
        "pdf/a-2b" | "pdfa-2b" => "a2b",
        "pdf/a-2u" | "pdfa-2u" => "a2u",
        "pdf/a-3a" | "pdfa-3a" => "a3a",
        "pdf/a-3b" | "pdfa-3b" => "a3b",
        "pdf/a-3u" | "pdfa-3u" => "a3u",
        "pdf/a-4" | "pdfa-4" => "a4",
        "pdf/a-4e" | "pdfa-4e" => "a4e",
        "pdf/a-4f" | "pdfa-4f" => "a4f",

        "pdf/ua-1" | "pdfua-1" => "ua1",

        "pdf/x-1a:2001" | "pdfx-1a-2001" => "pdf-x-1a-2001",
        "pdf/x-1a:2003" | "pdfx-1a-2003" => "pdf-x-1a-2003",
        "pdf/x-3:2002" | "pdfx-3-2002" => "pdf-x-3-2002",
        "pdf/x-3:2003" | "pdfx-3-2003" => "pdf-x-3-2003",
        "pdf/x-4" | "pdfx-4" => "pdf-x-4",
        "pdf/x-4p" | "pdfx-4p" => "pdf-x-4p",
        _ => return None,
    };
    Some(native.to_string())
}

fn strip_quotes(value: &str) -> String {
    let v = value.trim();
    if (v.starts_with('"') && v.ends_with('"') && v.len() >= 2)
        || (v.starts_with('\'') && v.ends_with('\'') && v.len() >= 2)
    {
        v[1..v.len() - 1].to_string()
    } else {
        v.to_string()
    }
}

fn map_ro_pdf_tag_type(value: &str) -> Option<String> {
    let v = value.to_ascii_lowercase();
    let native = match v.as_str() {
        "auto" => "auto",
        "none" => "none",
        "artifact" => "artifact",
        "part" => "part",
        "art" => "article",
        "sect" => "section",
        "div" => "div",
        "blockquote" => "block-quote",
        "caption" => "caption",
        "toc" => "toc",
        "toci" => "toci",
        "index" => "index",
        "nonstruct" => "non-struct",
        "h1" => "h1",
        "h2" => "h2",
        "h3" => "h3",
        "h4" => "h4",
        "h5" => "h5",
        "h6" => "h6",
        "p" => "p",
        "l" => "l",
        "li" => "li",
        "lbl" => "lbl",
        "lbody" => "l-body",
        "table" => "table",
        "tr" => "tr",
        "th" => "th",
        "td" => "td",
        "thead" => "thead",
        "tbody" => "tbody",
        "tfoot" => "tfoot",
        "span" => "span",
        "quote" => "inline-quote",
        "note" => "note",
        "reference" => "reference",
        "bibentry" => "bib-entry",
        "code" => "code",
        "link" => "link",
        "annot" => "annot",
        "figure" => "figure",
        "formula" => "formula",
        "form" => "form",

        "h" | "private" | "ruby" | "rb" | "rt" | "rp" | "warichu" | "wt" | "wp" => return None,
        _ => return None,
    };
    Some(native.to_string())
}

fn map_prince_pdf_tag_type(value: &str) -> Option<String> {
    let v = value.to_ascii_lowercase();
    let native = match v.as_str() {
        "auto" => "auto",
        "none" => "none",
        "artifact" => "artifact",
        "part" => "part",
        "art" => "article",
        "sect" => "section",
        "div" => "div",
        "index" => "index",
        "blockquote" => "block-quote",
        "caption" => "caption",
        "toc" => "toc",
        "toci" => "toci",
        "p" => "p",
        "h1" => "h1",
        "h2" => "h2",
        "h3" => "h3",
        "h4" => "h4",
        "h5" => "h5",
        "h6" => "h6",
        "l" => "l",
        "li" => "li",
        "lbl" => "lbl",
        "lbody" => "l-body",
        "span" => "span",
        "quote" => "inline-quote",
        "table" => "table",
        "bibentry" => "bib-entry",
        "code" => "code",
        "figure" => "figure",
        "formula" => "formula",
        "note" => "note",
        "reference" => "reference",

        "dl" | "dl-div" | "dt" | "dd" => return None,
        _ => return None,
    };
    Some(native.to_string())
}

fn is_known_foreign(lower_property: &str) -> bool {
    required_compat_for(lower_property).is_some()
}

/// Prince takes each of its properties also without the leading hyphen: `prince-x` is `-prince-x`.
fn prince_canonical_property(lower_property: &str) -> std::borrow::Cow<'_, str> {
    if lower_property.starts_with("prince-") {
        std::borrow::Cow::Owned(format!("-{lower_property}"))
    } else {
        std::borrow::Cow::Borrowed(lower_property)
    }
}

pub(crate) fn required_compat_for(lower_property: &str) -> Option<CompatMode> {
    match &*prince_canonical_property(lower_property) {
        "-ro-pdf-conformance"
        | "-ro-pdf-format"
        | "-ro-pdf-tag-type"
        | "-ro-height"
        | "-ro-block-size"
        | "-ro-source"
        | "-ro-source-page"
        | "-ro-source-area"
        | "-ro-pdf-overprint"
        | "-ro-pdf-overprint-content"
        | "-ro-media-size"
        | "-ro-crop-size"
        | "-ro-art-size"
        | "-ro-page-clip"
        | "-ro-crop-mark-length"
        | "-ro-crop-mark-offset"
        | "-ro-bleed-width"
        | "-ro-pdf-bookmark-level"
        | "-ro-bleed-mark-length"
        | "-ro-bleed-mark-offset"
        | "-ro-registration-mark-offset"
        | "-ro-registration-mark-size"
        | "-ro-marks-color"
        | "-ro-marks-offset"
        | "-ro-marks-width"
        | "-ro-image-recompression"
        | "-ro-image-resampling"
        | "-ro-image-resolution"
        | "-ro-image-clip-path"
        | "-ro-image-interactivity"
        | "-ro-image-orientation"
        | "-ro-pdf-page-rotation"
        | "-ro-pdf-text-rendering"
        | "-ro-paint-reordering"
        | "-ro-font-embedding-type"
        | "-ro-glyph-layout-mode"
        | "-ro-rasterization"
        | "-ro-rasterization-max-size"
        | "-ro-rasterization-supersampling"
        | "-ro-pdf-shape-optimization"
        | "-ro-passdown-styles"
        | "-ro-bookmarks-enabled"
        | "-ro-tab-size"
        | "text-justify-ext"
        | "-ro-target-candidate"
        | "-ro-truncate-margin-after-break"
        | "-ro-column-clip"
        | "-ro-listitem-value"
        | "-ro-counter-set"
        | "-ro-overflow-clip-margin"
        | "-ro-replacedelement"
        | "-ro-rowspan"
        | "-ro-scale-content"
        | "-ro-position-origin"
        | "-ro-line-break-opportunity"
        | "-ro-object-slice"
        | "-ro-marker-side"
        | "-ro-border-length"
        | "-ro-footnote-fragmentation"
        | "-ro-float-offset"
        | "-ro-float-reference"
        | "-ro-sidenote-align"
        | "-ro-sidenote-avoid"
        | "-ro-sidenote-offset"
        | "-ro-line-grid"
        | "-ro-line-snap"
        | "-ro-pdf-attachment-description"
        | "-ro-pdf-attachment-location"
        | "-ro-pdf-attachment-mime-type"
        | "-ro-pdf-attachment-name"
        | "-ro-pdf-attachment-url"
        | "-ro-pdf-page-label"
        | "-ro-anchor"
        | "-ro-destination-area"
        | "-ro-link"
        | "-ro-link-area"
        | "-ro-link-color"
        | "-ro-link-colour"
        | "-ro-link-border-color"
        | "-ro-link-border-colour"
        | "-ro-link-border-width"
        | "-ro-link-border-style"
        | "-ro-text-replace"
        | "-ro-alt-text"
        | "-ro-pdf-tag-alt"
        | "-ro-pdf-tag-actual-text"
        | "-ro-pdf-tag-expanded"
        | "-ro-pdf-tag-header-cell-scope"
        | "-ro-pdf-tag-table-summary"
        | "-ro-pdf-tag-form"
        | "-ro-pdf-tag-form-checked"
        | "-ro-pdf-tag-form-name"
        | "-ro-hyphenate-limit-lines"
        | "-ro-hyphenate-word-length"
        | "-ro-barcode"
        | "-ro-barcode-checkdigit-mode"
        | "-ro-barcode-color"
        | "-ro-barcode-colour"
        | "-ro-barcode-composite-content"
        | "-ro-barcode-composite-type"
        | "-ro-barcode-content"
        | "-ro-barcode-ecc-level"
        | "-ro-barcode-encoding"
        | "-ro-barcode-font-family"
        | "-ro-barcode-font-size"
        | "-ro-barcode-human-readable-affix"
        | "-ro-barcode-human-readable-position"
        | "-ro-barcode-letter-spacing"
        | "-ro-barcode-reader-initialization"
        | "-ro-barcode-size"
        | "-ro-barcode-structured-append"
        | "-ro-barcode-structured-append-position"
        | "-ro-barcode-symbol-width"
        | "-ro-barcode-type"
        | "-ro-qrcode-content"
        | "-ro-qrcode-ecc-level"
        | "-ro-qrcode-encoding"
        | "-ro-qrcode-size"
        | "-ro-qrcode-errorcorrectionlevel"
        | "-ro-qrcode-forcedcolors"
        | "-ro-qrcode-quality"
        | "-ro-change-bar"
        | "-ro-change-bar-align"
        | "-ro-change-bar-color"
        | "-ro-change-bar-colour"
        | "-ro-change-bar-exclusion"
        | "-ro-change-bar-name"
        | "-ro-change-bar-offset"
        | "-ro-change-bar-width"
        | "-ro-flow-from"
        | "-ro-flow-into"
        | "-ro-colorbar-top-left"
        | "-ro-colorbar-top-right"
        | "-ro-colorbar-bottom-left"
        | "-ro-colorbar-bottom-right"
        | "-ro-colorbar-left-top"
        | "-ro-colorbar-left-bottom"
        | "-ro-colorbar-right-top"
        | "-ro-colorbar-right-bottom"
        | "-ro-colorbar-offset"
        | "-ro-marks"
        | "-ro-pdf-form-field-flags"
        | "-ro-pdf-form-field-maxlength"
        | "-ro-pdf-signature-field-lock"
        | "-ro-pdf-signature-field-name"
        | "-ro-comment-style"
        | "-ro-comment-color"
        | "-ro-comment-content"
        | "-ro-comment-start"
        | "-ro-comment-end"
        | "-ro-comment-title"
        | "-ro-comment-author"
        | "-ro-comment-date"
        | "-ro-comment-dateformat"
        | "-ro-comment-position"
        | "-ro-comment-state"
        | "-ro-comment-statemodel"
        | "-ro-comment-subject"
        | "-ro-comment-start"
        | "-ro-comment-end"
        | "-ro-pdf-signature"
        | "-ro-blank-page-content"
        | "-ro-keep-with-previous"
        | "-ro-orphans-fragments" => Some(CompatMode::PdfReactor),

        "-prince-pdf-page-layout"
        | "-prince-pdf-page-mode"
        | "-prince-pdf-display-doc-title"
        | "-prince-pdf-duplex"
        | "-prince-pdf-paper-tray"
        | "-prince-pdf-print-scaling"
        | "-prince-pdf-annotation-type"
        | "-prince-pdf-annotation-color"
        | "-prince-pdf-annotation-contents"
        | "-prince-pdf-annotation-title"
        | "-prince-pdf-annotation-icon"
        | "-prince-pdf-annotation-author"
        | "-prince-pdf-annotation-createdate"
        | "-prince-pdf-annotation-modifydate"
        | "-prince-pdf-annotation-position"
        | "-prince-pdf-tag-type"
        | "-prince-pdf-profile"
        | "-prince-pdf-output-intent"
        | "-prince-pdf-color-conversion"
        | "-prince-pdf-color-options"
        | "-prince-fallback-cmyk-profile"
        | "-prince-filter-resolution"
        | "-prince-pdf-role-map"
        | "-prince-pdf-tagged"
        | "-prince-pdf-xmp"
        | "-prince-pdf-script"
        | "-prince-pdf-event-scripts"
        | "-prince-pdf-page-colorspace"
        | "-prince-mark-length"
        | "-prince-mark-offset"
        | "-prince-mark-width"
        | "-prince-image-magic"
        | "-prince-image-resolution"
        | "-prince-background-image-resolution"
        | "background-image-resolution"
        | "-prince-rotate-body"
        | "text-overline"
        | "text-overline-color"
        | "text-overline-style"
        | "text-underline"
        | "text-underline-color"
        | "text-underline-style"
        | "text-line-through"
        | "text-line-through-color"
        | "text-line-through-style"
        | "-prince-text-overline"
        | "-prince-text-overline-color"
        | "-prince-text-overline-style"
        | "-prince-text-underline"
        | "-prince-text-underline-color"
        | "-prince-text-underline-style"
        | "-prince-text-line-through"
        | "-prince-text-line-through-color"
        | "-prince-text-line-through-style"
        | "-prince-lang"
        | "-prince-shrink-to-fit"
        | "-prince-table-column-span"
        | "-prince-table-row-span"
        | "-prince-caption-page"
        | "caption-page"
        | "-prince-flow"
        | "-prince-tab-size"
        | "-prince-border-clip"
        | "-prince-baseline-grid"
        | "line-stacking-strategy"
        | "-prince-line-stacking-strategy"
        | "-prince-pdf-destination"
        | "-prince-pdf-page-label"
        | "-prince-bookmark-target"
        | "-prince-bookmark-label"
        | "-prince-bookmark-level"
        | "-prince-bookmark-state"
        | "-prince-clear"
        | "-prince-hyphens"
        | "-prince-hyphenate-character"
        | "-prince-text-justify"
        | "-prince-trim"
        | "-prince-hyphenate-before"
        | "-prince-hyphenate-after"
        | "-prince-footnote-policy"
        | "-prince-pdf-form"
        | "-prince-pdf-open-action"
        | "-prince-pdf-link-type"
        | "-prince-pdf-tag-title"
        | "-prince-expansion-text"
        | "-prince-link"
        | "-prince-text-replace"
        | "-prince-tooltip"
        | "-prince-alt-text"
        | "-prince-page-fill"
        | "-prince-change-line-breaks-for-pagination"
        | "-prince-line-break-choices"
        | "-prince-forced-breaks"
        | "-prince-n-lines"
        | "-prince-resize-adjust"
        | "-prince-resize-options"
        | "-prince-spread-length-options"
        | "-prince-text-wrap"
        | "-prince-wrap-inside"
        | "-prince-pdf-signature"
        | "-prince-signature"
        | "-prince-blank-page-content"
        | "-prince-keep-with-previous"
        | "-prince-orphans-fragments"
        | "-prince-margin-inside"
        | "margin-inside"
        | "-prince-margin-outside"
        | "margin-outside"
        | "-prince-margin-alt"
        | "-prince-page-group"
        | "-prince-hyphenate-limit-lines"
        | "-prince-hyphenate-patterns"
        | "-prince-hyphenate-lines"
        | "-prince-linebreak-magic"
        | "-prince-float-policy"
        | "float-policy"
        | "-prince-float-tail"
        | "float-tail"
        | "-prince-float-modifier"
        | "float-modifier"
        | "-prince-float-defer-column"
        | "float-defer-column"
        | "-prince-float-defer-page"
        | "float-defer-page"
        | "-prince-float-reference"
        | "-prince-float-placement"
        | "-prince-float"
        | "-prince-pdf-form-field-font-size" => Some(CompatMode::Prince),

        "-bfo-bookmark-target"
        | "-bfo-page-label"
        | "-bfo-index"
        | "-bfo-pdf-tag"
        | "-bfo-raster-resolution"
        | "-bfo-text-decoration-skip-ink-clearance"
        | "-bfo-trim"
        | "-bfo-trim-top"
        | "-bfo-trim-right"
        | "-bfo-trim-bottom"
        | "-bfo-trim-left"
        | "-bfo-trim-size" => Some(CompatMode::Prince),

        _ => None,
    }
}

fn apply_rewrites(
    css: &str,
    injections: &[Injection],
    value_replacements: &[ValueReplacement],
    tail_descriptors: &[TailDescriptor],
) -> String {
    let mut sorted_injections = injections.to_vec();
    sorted_injections.sort_by_key(|i| i.before_close_byte);
    let mut sorted_replacements = value_replacements.to_vec();
    sorted_replacements.sort_by_key(|replacement| replacement.start_byte);

    let extra_tail = tail_descriptors_to_css(tail_descriptors);
    let mut out = String::with_capacity(
        css.len()
            + sorted_injections
                .iter()
                .map(|injection| injection.native_declaration.len() + 1)
                .sum::<usize>()
            + sorted_replacements
                .iter()
                .map(|replacement| replacement.replacement.len())
                .sum::<usize>()
            + extra_tail.len(),
    );

    let mut cursor = 0usize;
    let mut injection_index = 0usize;
    let mut replacement_index = 0usize;
    while injection_index < sorted_injections.len() || replacement_index < sorted_replacements.len()
    {
        let next_injection = sorted_injections.get(injection_index);
        let next_replacement = sorted_replacements.get(replacement_index);
        let apply_replacement = match (next_injection, next_replacement) {
            (Some(injection), Some(replacement)) => {
                replacement.start_byte <= injection.before_close_byte
            },
            (None, Some(_)) => true,
            (Some(_), None) => false,
            (None, None) => break,
        };

        if apply_replacement {
            let replacement = &sorted_replacements[replacement_index];
            replacement_index += 1;
            if replacement.start_byte < cursor
                || replacement.end_byte < replacement.start_byte
                || replacement.end_byte > css.len()
            {
                continue;
            }
            out.push_str(&css[cursor..replacement.start_byte]);
            out.push_str(&replacement.replacement);
            cursor = replacement.end_byte;
            continue;
        }

        let injection = &sorted_injections[injection_index];
        injection_index += 1;
        let close = injection.before_close_byte;
        if close < cursor || close > css.len() {
            continue;
        }
        out.push_str(&css[cursor..close]);

        let needs_separator = out.trim_end().ends_with(|c: char| c != ';' && c != '{');
        if needs_separator {
            out.push(';');
        }
        out.push(' ');
        out.push_str(&injection.native_declaration);
        cursor = close;
    }
    out.push_str(&css[cursor..]);
    out.push_str(&extra_tail);
    out
}

fn tail_descriptors_to_css(descriptors: &[TailDescriptor]) -> String {
    if descriptors.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n:root {");
    for d in descriptors {
        out.push(' ');
        out.push_str(&d.native_declaration);
    }
    out.push_str(" }\n");
    out
}

fn skip_to_decl_end_byte<'i>(parser: &mut Parser<'i, '_>) -> usize {
    loop {
        let snapshot = parser.state();
        match parser.next_including_whitespace_and_comments() {
            Ok(token) => match token.clone() {
                Token::Semicolon => {
                    return snapshot.position().byte_index();
                },
                Token::CloseCurlyBracket => {
                    parser.reset(&snapshot);
                    return snapshot.position().byte_index();
                },
                Token::Function(_)
                | Token::ParenthesisBlock
                | Token::SquareBracketBlock
                | Token::CurlyBracketBlock => {
                    let _ = parser.parse_nested_block(|inner| -> Result<(), ParseError<'i, ()>> {
                        while inner.next_including_whitespace_and_comments().is_ok() {}
                        Ok(())
                    });
                },
                _ => {},
            },
            Err(_) => {
                return snapshot.position().byte_index();
            },
        }
    }
}

fn ascii_lower(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        out.push(c.to_ascii_lowercase());
    }
    out
}

fn collapse_whitespace_ascii_lower(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = true;
    for c in s.chars() {
        if c.is_ascii_whitespace() {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            out.push(c.to_ascii_lowercase());
            in_ws = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn find_containing_close_brace(full_css: &str, line: u32, column: u32) -> Option<usize> {
    let line_start = line_column_to_byte(full_css, line, column)?;
    let bytes = full_css.as_bytes();
    let mut depth: i32 = 0;
    let mut i = line_start;
    let mut in_string: Option<u8> = None;
    let mut in_comment = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_comment {
            if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                in_comment = false;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(quote) = in_string {
            if b == 92 {
                i += 2;
                continue;
            }
            if b == quote {
                in_string = None;
            }
            i += 1;
            continue;
        }
        match b {
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'*' => {
                in_comment = true;
                i += 2;
                continue;
            },
            b'"' | b'\'' => {
                in_string = Some(b);
                i += 1;
                continue;
            },
            b'{' => {
                depth += 1;
                i += 1;
            },
            b'}' => {
                if depth == 0 {
                    return Some(i);
                }
                depth -= 1;
                i += 1;
            },
            _ => i += 1,
        }
    }
    (depth == 0).then_some(bytes.len())
}

fn line_column_to_byte(css: &str, line: u32, column: u32) -> Option<usize> {
    let mut current_line: u32 = 1;
    let mut current_col: u32 = 1;
    for (idx, ch) in css.char_indices() {
        if current_line == line && current_col == column {
            return Some(idx);
        }
        if ch == '\n' {
            current_line += 1;
            current_col = 1;
        } else {
            current_col += 1;
        }
    }
    None
}

#[cfg(test)]
mod prince_bookmark_tests {
    use super::{CompatMode, translate_compat};

    #[test]
    fn binding_margin_translation_preserves_declaration_order() {
        for css in [
            "@page{-prince-margin-inside:30pt;margin:10pt}",
            "@page{margin:10pt;-prince-margin-inside:30pt}",
            "@page{-prince-margin-inside:var(--binding)!important;margin:10pt}",
        ] {
            assert_eq!(
                translate_compat(css, CompatMode::Prince).rewritten,
                css.replace("-prince-margin-inside", "-bd-margin-inside")
            );
        }
    }

    /// Prince 16.2 takes the bookmark properties also without the leading hyphen (`prince-bookmark-level`, as in
    /// style sheets written for Prince 5): the vendored Prince bookmarks `div.x { prince-bookmark-level: 2 }`.
    #[test]
    fn prince_takes_the_bookmark_properties_without_the_leading_hyphen() {
        assert_eq!(
            translate_compat(
                "h2 { prince-bookmark-level: 1; prince-bookmark-label: 'L'; prince-bookmark-state: closed; \
                 prince-bookmark-target: url(#t) }",
                CompatMode::Prince,
            )
            .rewritten,
            "h2 { prince-bookmark-level: 1; prince-bookmark-label: 'L'; prince-bookmark-state: closed; \
             prince-bookmark-target: url(#t) ; bookmark-level: 1; bookmark-label: 'L'; bookmark-state: closed; \
             bookmark-target: url(#t);}"
        );
    }
}

#[cfg(test)]
mod prince_side_margin_box_tests {
    use super::{CompatMode, translate_compat};

    #[test]
    fn prince_takes_left_and_right_as_the_middle_margin_boxes() {
        let css = "@page { @left { content: a } @RIGHT { content: b } @left-top { content: c } @right-bottom { content: d } }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@page { @left-middle { content: a } @right-middle { content: b } @left-top { content: c } @right-bottom { content: d } }"
        );
        for mode in [CompatMode::None, CompatMode::PdfReactor] {
            assert_eq!(translate_compat(css, mode).rewritten, css);
        }
    }

    /// Prince 17 takes `@top` and `@bottom` as the center boxes of their edges; the corner and side boxes stay.
    #[test]
    fn prince_takes_top_and_bottom_as_the_center_margin_boxes() {
        let css = "@page { @top { content: a } @bottom { content: b } @top-left { content: c } @bottom-right-corner { content: d } }";
        assert_eq!(
            translate_compat(css, CompatMode::Prince).rewritten,
            "@page { @top-center { content: a } @bottom-center { content: b } @top-left { content: c } @bottom-right-corner { content: d } }"
        );
        assert_eq!(translate_compat(css, CompatMode::None).rewritten, css);
    }
}

#[cfg(test)]
mod prince_text_replace_tests {
    use super::{CompatMode, translate_compat};

    /// Prince 16.2 takes each of its properties also without the leading hyphen (`prince-image-resolution`).
    #[test]
    fn prince_takes_a_property_without_the_leading_hyphen() {
        for property in ["prince-image-resolution", "-prince-image-resolution"] {
            let css = format!("img {{ {property}: 150dpi }}");
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                format!("img {{ {property}: 150dpi ; -bd-image-resolution: 150dpi;}}")
            );
        }
    }

    /// Prince 16.2 takes `text-replace` pairs also without the leading hyphen (`prince-text-replace`).
    #[test]
    fn prince_takes_text_replace_without_the_leading_hyphen() {
        for property in ["prince-text-replace", "-prince-text-replace"] {
            let css = format!(r#"p {{ {property}: "s" "f" "'" "`" }}"#);
            assert_eq!(
                translate_compat(&css, CompatMode::Prince).rewritten,
                format!(
                    r#"p {{ {property}: "s" "f" "'" "`" ; -bd-text-replace: "s" "f" "'" "`";}}"#
                )
            );
        }
    }
}

#[cfg(test)]
mod prince_rotate_body_tests {
    use super::{CompatMode, translate_compat};

    /// Prince 16.2 turns the page body for `prince-rotate-body` without the leading hyphen (the print-css.rocks
    /// prince-table-tricks lesson).
    #[test]
    fn prince_takes_rotate_body_without_the_leading_hyphen() {
        assert_eq!(
            translate_compat("@page { prince-rotate-body: 90deg }", CompatMode::Prince).rewritten,
            "@page { prince-rotate-body: 90deg ; -bd-rotate-body: 90deg;}"
        );
    }
}

#[cfg(test)]
mod prince_caption_page_tests {
    use super::{CompatMode, translate_compat};

    /// Prince 16.2 places captions by `prince-caption-page` and its alias `caption-page`, both without the leading
    /// hyphen (the print-css.rocks prince-table-tricks lesson; a probe of `caption-page: following`).
    #[test]
    fn prince_takes_caption_page_without_the_leading_hyphen() {
        assert_eq!(
            translate_compat(
                "caption { prince-caption-page: following } table { caption-page: all }",
                CompatMode::Prince
            )
            .rewritten,
            "caption { prince-caption-page: following ; -bd-caption-page: following;} table { caption-page: all ; \
             -bd-caption-page: all;}"
        );
    }
}

#[cfg(test)]
mod pdfreactor_page_and_bookmark_tests {
    use super::{CompatMode, translate_compat};

    /// PDFreactor 12.7.2 gives `-ro-bleed-width: 10pt` the page boxes of `bleed: 10pt` and outlines a `div` with
    /// `-ro-pdf-bookmark-level: 1` as with `bookmark-level: 1`.
    #[test]
    fn pdfreactor_takes_bleed_width_as_bleed_and_pdf_bookmark_level_as_bookmark_level() {
        assert_eq!(
            translate_compat(
                "@page { -ro-bleed-width: 10pt } div { -ro-pdf-bookmark-level: 1 }",
                CompatMode::PdfReactor,
            )
            .rewritten,
            "@page { -ro-bleed-width: 10pt ; bleed: 10pt;} div { -ro-pdf-bookmark-level: 1 ; bookmark-level: 1;}"
        );
    }
}

#[cfg(test)]
mod pdfreactor_footnote_fragmentation_tests {
    use super::{CompatMode, translate_compat};

    /// PDFreactor 12.7.2 splits footnote bodies under `-ro-footnote-fragmentation: auto` and, under `none`, keeps a
    /// body whole on the page of its call, which moves with it (`-bd-footnote-fragmentation: break`).
    #[test]
    fn pdfreactor_takes_footnote_fragmentation_auto_as_continue_and_none_as_break() {
        assert_eq!(
            translate_compat(
                "a { -ro-footnote-fragmentation: auto } b { -ro-footnote-fragmentation: none }",
                CompatMode::PdfReactor,
            )
            .rewritten,
            "a { -ro-footnote-fragmentation: auto ; -bd-footnote-fragmentation: continue;} \
             b { -ro-footnote-fragmentation: none ; -bd-footnote-fragmentation: break;}"
        );
    }
}

#[cfg(test)]
mod prince_hyphenation_tests {
    use super::{CompatMode, translate_compat};

    #[test]
    fn prince_hyphenate_lines_uses_the_standard_line_limit() {
        for property in ["prince-hyphenate-lines", "-prince-hyphenate-lines"] {
            for value in ["0", "1", "2", "no-limit", "var(--limit)"] {
                let source = format!("p {{ {property}: {value}; }}");
                let translated = translate_compat(&source, CompatMode::Prince);
                assert!(
                    translated
                        .rewritten
                        .contains(&format!("hyphenate-limit-lines: {value};"))
                );
                assert!(!translated.rewritten.contains("-bd-hyphenate-lines"));
            }
        }
    }
}

#[cfg(test)]
mod prince_trim_tests {
    use super::{CompatMode, translate_compat};

    #[test]
    fn prince_trim_preserves_page_edge_lengths_and_cascade_values() {
        for value in [
            "auto",
            "1pt",
            "1pt 2pt 3pt 4pt",
            "calc(2pt + 1em)",
            "var(--trim)",
        ] {
            let source = format!("@page {{ -prince-trim: {value}; }}");
            let translated = translate_compat(&source, CompatMode::Prince);
            assert!(
                translated
                    .rewritten
                    .contains(&format!("-bd-prince-trim: {value};"))
            );
            assert!(!translated.rewritten.contains("-bd-pdf-crop-size"));
        }
    }
}

#[cfg(test)]
mod grid_lanes_property_projection_tests {
    use super::{CompatMode, translate_compat};

    #[test]
    fn fit_tolerance_projects_to_the_typed_internal_property() {
        let stylesheet = "@supports (fit-tolerance: 5px) { .lanes { FIT-TOLERANCE : 20%; } .normal { fit-tolerance: normal } .unbounded { fit-tolerance: infinite } }";
        assert_eq!(
            translate_compat(stylesheet, CompatMode::None).rewritten,
            "@supports (masonry-slack: 5px) { .lanes { masonry-slack : 20%; } .normal { masonry-slack: infinite } .unbounded { masonry-slack: auto } }"
        );
    }

    #[test]
    fn fit_tolerance_text_outside_property_positions_is_unchanged() {
        let stylesheet = r#"/* fit-tolerance: 1px */ .x { --fit-tolerance: 2px; content: "fit-tolerance: 3px"; }"#;
        assert!(translate_compat(stylesheet, CompatMode::None).is_borrowed());
    }

    #[test]
    fn grid_lanes_pack_projects_to_the_typed_grid_flow_carrier() {
        let stylesheet = "@supports (grid-lanes-pack:/* leading */dense) { .lanes { GRID-LANES-PACK : normal/* trailing */; } }";
        assert_eq!(
            translate_compat(stylesheet, CompatMode::None).rewritten,
            "@supports (grid-auto-flow:/* leading */dense) { .lanes { grid-auto-flow : row/* trailing */; } }"
        );
    }

    #[test]
    fn invalid_grid_lanes_pack_values_remain_unsupported() {
        for stylesheet in [
            ".x { grid-lanes-pack: auto; }",
            ".x { grid-lanes-pack: normal dense; }",
            ".x { grid-lanes-pack: dense reverse; }",
        ] {
            assert!(
                translate_compat(stylesheet, CompatMode::None).is_borrowed(),
                "{stylesheet}"
            );
        }
    }

    #[test]
    fn grid_lanes_direction_remains_native() {
        let stylesheet = ".columns { grid-lanes-direction: column track-reverse; } .rows { grid-lanes-direction: row fill-reverse track-reverse !important; }";
        assert_eq!(
            translate_compat(stylesheet, CompatMode::None).rewritten,
            stylesheet
        );
    }
}

#[cfg(test)]
mod pdfreactor_line_tests {
    use super::{CompatMode, translate_compat};

    /// PDFreactor 12.7.2 inherits a percentage line-height as the length it computes to (CSS 2.1 §10.8.1): a 30px
    /// child of `line-height: 200%; font-size: 10px` takes 20px lines, as in Chromium.
    #[test]
    fn pdfreactor_keeps_a_percentage_line_height() {
        assert!(
            translate_compat("div { line-height: 130% }", CompatMode::PdfReactor).is_borrowed()
        );
    }

    /// PDFreactor 12.7.2 breaks a line once for a preserved `\A` that ends a content string (CSS Text 3 §4.1.2):
    /// `::before { content: "Alpha\A"; white-space: pre }` puts the following text on the next line, as in
    /// Chromium.
    #[test]
    fn pdfreactor_keeps_a_content_string_that_ends_in_a_line_break() {
        assert!(
            translate_compat(
                r#"p::before { content: "Alpha\A"; white-space: pre }"#,
                CompatMode::PdfReactor
            )
            .is_borrowed()
        );
    }
}

#[cfg(test)]
mod pdfreactor_oblique_tests {
    use super::{CompatMode, translate_compat};

    /// PDFreactor 12.7.2 sets `oblique` in the italic face (Tinos-Italic, no shear) and ignores a declaration with an
    /// oblique angle (`font-style: oblique 30deg` and `font: oblique 30deg 40px Tinos` stay upright at the inherited
    /// size).
    #[test]
    fn pdfreactor_takes_oblique_as_italic_and_ignores_an_oblique_angle() {
        for (css, expected) in [
            ("p { font-style: oblique }", "p { font-style: italic }"),
            (
                "p { font: oblique 105% serif }",
                "p { font: italic 105% serif }",
            ),
            (
                "p { color: red; font-style: oblique -14deg; margin: 0 }",
                "p { color: red;  margin: 0 }",
            ),
            ("p { font: oblique 30deg 40px Tinos }", "p { }"),
        ] {
            assert_eq!(
                translate_compat(css, CompatMode::PdfReactor).rewritten,
                expected
            );
        }
        assert!(translate_compat("p { font-style: oblique }", CompatMode::None).is_borrowed());
    }
}

#[cfg(test)]
mod pdfreactor_comment_tests {

    #[test]
    fn comment_positions_keep_the_requested_page_side() {
        for side in ["left", "right"] {
            let source = format!("span{{-ro-comment-position:page-{side}}}");
            let translated = translate_compat(&source, CompatMode::PdfReactor);
            assert!(
                translated
                    .rewritten
                    .contains(&format!("-bd-pdf-comment-position: page-{side}"))
            );
            let parsed = crate::declaration_parser::parse_inline_style_block(
                &format!("-bd-pdf-comment-position:page-{side}"),
                selectors::matching::QuirksMode::NoQuirks,
            );
            assert_eq!(parsed.as_typed().declarations().len(), 1);
        }
    }

    #[test]
    fn comment_range_and_content_values_use_the_native_parser() {
        for (source, count) in [
            (
                "-bd-pdf-comment-start:'id';-bd-pdf-comment-end:'id' 'group';-bd-pdf-comment-contents:content()",
                3,
            ),
            ("-bd-pdf-comment-start:'a' 'b' 'c'", 0),
            ("-bd-pdf-comment-contents:content(invalid)", 0),
        ] {
            let parsed = crate::declaration_parser::parse_inline_style_block(
                source,
                selectors::matching::QuirksMode::NoQuirks,
            );
            assert_eq!(parsed.as_typed().declarations().len(), count, "{source}");
        }
    }

    #[test]
    fn translation_keeps_comment_ranges_and_element_content() {
        let source = "span{-ro-comment-start:'id' 'group';-ro-comment-end:'id' 'group';-ro-comment-content:content()}";
        let result = translate_compat(source, CompatMode::PdfReactor);
        for property in [
            "-bd-pdf-comment-start",
            "-bd-pdf-comment-end",
            "-bd-pdf-comment-contents",
        ] {
            assert!(
                result.rewritten.contains(property),
                "{property}: {}",
                result.rewritten
            );
        }
    }
    use super::{CompatMode, translate_compat};

    #[test]
    fn comment_styles_reject_native_only_keywords() {
        for value in ["none", "auto", "invalid"] {
            let source = format!("span{{-ro-comment-style:{value}}}");
            let result = translate_compat(&source, CompatMode::PdfReactor);
            assert!(!result.rewritten.contains("-bd-pdf-comment:"), "{value}");
        }
    }

    #[test]
    fn comment_none_retains_the_native_string_reset() {
        for property in ["content", "title"] {
            let source = format!("span{{-ro-comment-{property}:none}}");
            let result = translate_compat(&source, CompatMode::PdfReactor);
            let native = if property == "content" {
                "contents"
            } else {
                property
            };
            assert!(
                result
                    .rewritten
                    .contains(&format!("-bd-pdf-comment-{native}: none"))
            );
        }
    }

    #[test]
    fn comment_styles_retain_deferred_values_for_the_native_parser() {
        for value in [
            "note",
            "invisible",
            "attr(commentstyle -ro-ident)",
            "var(--style)",
        ] {
            let source = format!("span{{-ro-comment-style:{value}}}");
            let result = translate_compat(&source, CompatMode::PdfReactor);
            assert!(result.rewritten.contains("-bd-pdf-comment:"), "{value}");
            assert!(
                !result.rewritten.contains("-bd-pdf-comment: auto"),
                "{value}"
            );
        }
    }
}
