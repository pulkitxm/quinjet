use ratatui::buffer::{Buffer, Cell};
use ratatui::widgets::Widget;
use ratatui_image::Image;
use ratatui_image::protocol::Protocol;

use super::{Frame, Rect};

const PLACEHOLDER: char = '\u{10EEEE}';

pub(super) struct KittyPlacement {
    transmit: String,
    rows: Vec<Vec<Cell>>,
}

impl KittyPlacement {
    pub(super) fn new(encoded: &Protocol) -> Option<Self> {
        let size = encoded.size();
        if size.width == 0 || size.height == 0 {
            return None;
        }
        let area = Rect::new(0, 0, size.width, size.height);
        let mut buffer = Buffer::empty(area);
        Image::new(encoded).render(area, &mut buffer);
        let mut transmit = String::new();
        let mut rows = Vec::with_capacity(usize::from(size.height));
        for y in 0..size.height {
            let mut row = Vec::with_capacity(usize::from(size.width));
            for x in 0..size.width {
                let mut cell = buffer.cell((x, y))?.clone();
                let (before, after) = cell.symbol().split_once(PLACEHOLDER)?;
                if !before.is_empty() {
                    transmit.push_str(before);
                    let placeholder = format!("{PLACEHOLDER}{after}");
                    let _cell = cell.set_symbol(&placeholder);
                }
                row.push(cell);
            }
            rows.push(row);
        }
        Some(Self { transmit, rows })
    }

    pub(super) fn render(
        &mut self,
        frame: &mut Frame<'_>,
        area: Rect,
        row_offset: u16,
        available_height: u16,
    ) -> bool {
        let visible = self
            .rows
            .iter()
            .skip(usize::from(row_offset))
            .take(usize::from(available_height));
        for (y, row) in (area.y..).zip(visible) {
            for (x, source) in (area.x..).zip(row) {
                let Some(cell) = frame.buffer_mut().cell_mut((x, y)) else {
                    return false;
                };
                *cell = source.clone();
                if !self.transmit.is_empty() {
                    let mut symbol = std::mem::take(&mut self.transmit);
                    symbol.push_str(source.symbol());
                    let _cell = cell.set_symbol(&symbol);
                }
            }
        }
        true
    }
}
