use super::ui_tree_canvas_text_table_wrap::wrap_cell;
use crate::raster_host::ui_tree_canvas_text_line_width::{SpanTextRenderers, span_line_width};
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use crate::render_model::{UiNode, UiTextSpan};
use unicode_segmentation::UnicodeSegmentation;

pub(in crate::raster_host) struct CellLine {
    pub(in crate::raster_host) label: String,
    pub(in crate::raster_host) spans: Vec<UiTextSpan>,
    pub(in crate::raster_host) indices: Vec<Option<usize>>,
    pub(super) width: usize,
}

impl CellLine {
    fn plain(label: String) -> Self {
        Self {
            width: super::estimated_cell_text_width(&label),
            label,
            spans: Vec::new(),
            indices: Vec::new(),
        }
    }
}

pub(super) struct CellSource<'a> {
    pub(super) metrics: UiTreeTextMetrics,
    renderers: SpanTextRenderers<'a>,
    label: &'a str,
    spans: &'a [UiTextSpan],
    ends: Vec<usize>,
}

impl<'a> CellSource<'a> {
    pub(super) fn new(
        node: &'a UiNode,
        renderers: SpanTextRenderers<'a>,
        metrics: UiTreeTextMetrics,
    ) -> Self {
        let label = node.props().label.as_str();
        let mut spans = node.props().text.spans.as_slice();
        /* WHY: 元の表と同じ UTF-8 列にのみ、区切り文字を含むオフセットを適用する。 */
        if !spans.iter().flat_map(|s| s.text.bytes()).eq(label.bytes()) {
            spans = &[];
        }
        let ends = spans
            .iter()
            .scan(0, |end, span| {
                *end += span.text.len();
                Some(*end)
            })
            .collect();
        Self {
            metrics,
            renderers,
            label,
            spans,
            ends,
        }
    }

    pub(super) fn lines(&self, cell: &str, width: usize) -> Vec<CellLine> {
        if self.spans.is_empty() || cell.is_empty() {
            return wrap_cell(cell, width)
                .into_iter()
                .map(CellLine::plain)
                .collect();
        }
        /* WHY: セルは元の label を split と trim したスライス。同じ文字のセルを検索で取り違えない。 */
        let offset = cell.as_ptr().addr() - self.label.as_ptr().addr();
        let ends: Vec<_> = cell
            .grapheme_indices(true)
            .map(|(start, text)| start + text.len())
            .collect();
        let mut result = Vec::new();
        let mut first = 0;
        let mut start = 0;
        while first < ends.len() {
            let mut last = first;
            let mut line = self.line(offset + start, offset + ends[first]);
            /* WHY: 長いセル全体を各行で計測し直さず、収まる末尾を倍増探索してから詰める。 */
            let mut step = 1;
            while last + step < ends.len() {
                let next = self.line(offset + start, offset + ends[last + step]);
                if next.width > width {
                    break;
                }
                line = next;
                last += step;
                step *= 2;
            }
            while step > 1 {
                step /= 2;
                if last + step >= ends.len() {
                    continue;
                }
                let next = self.line(offset + start, offset + ends[last + step]);
                if next.width <= width {
                    line = next;
                    last += step;
                }
            }
            result.push(line);
            start = ends[last];
            first = last + 1;
        }
        result
    }

    fn line(&self, start: usize, end: usize) -> CellLine {
        let mut spans = Vec::new();
        let mut indices = Vec::new();
        let first = self.ends.partition_point(|&at| at <= start);
        for index in first..self.spans.len() {
            let source = &self.spans[index];
            let stop = self.ends[index];
            let base = stop - source.text.len();
            if !source.text.is_empty() {
                let text =
                    source.text[start.saturating_sub(base)..end.min(stop) - base].to_string();
                spans.push(UiTextSpan {
                    text,
                    style: source.style,
                    link_target: source.link_target.clone(),
                });
                indices.push(Some(index));
            }
            if stop >= end {
                break;
            }
        }
        let width = span_line_width(self.renderers, &spans, self.metrics, false);
        CellLine {
            label: self.label[start..end].to_string(),
            spans,
            indices,
            width,
        }
    }
}
