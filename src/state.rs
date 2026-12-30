use crate::config::AppSettings;
use crate::hymns::{Hymn, SlideContent};
use crate::monitors::MonitorInfo;

pub const BASE_SLIDE_WIDTH: f32 = 1920.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideTypography {
    pub title_size: f32,
    pub number_size: f32,
    pub top_margin: f32,
}

/// Mirrors `slideShow.Slide.font_sizes(theHymn, scale)` so preview and fullscreen output match.
pub fn slide_typography(title: &str, width: f32) -> SlideTypography {
    let scale = (width / BASE_SLIDE_WIDTH).max(0.05);
    let base_title = if title.chars().count() >= 25 {
        200.0
    } else {
        230.0
    };
    SlideTypography {
        title_size: (base_title * scale).floor().max(8.0),
        number_size: (275.0 * scale).floor().max(8.0),
        top_margin: (40.0 * scale).floor(),
    }
}

#[derive(Debug, Clone)]
pub struct CoreState {
    pub settings: AppSettings,
    pub hymns: Vec<Hymn>,
    pub search_query: String,
    pub filtered_indices: Vec<usize>,
    pub selected_hymn_index: Option<usize>,
    pub queue: Vec<SlideContent>,
    pub queue_index: Option<usize>,
    pub preview: Option<SlideContent>,
    pub active_slide: Option<SlideContent>,
    pub monitors: Vec<MonitorInfo>,
    pub status_notice: Option<String>,
}

impl CoreState {
    pub fn new(settings: AppSettings, hymns: Vec<Hymn>, monitors: Vec<MonitorInfo>) -> Self {
        let filtered_indices = (0..hymns.len()).collect();
        Self {
            settings,
            hymns,
            search_query: String::new(),
            filtered_indices,
            selected_hymn_index: None,
            queue: Vec::new(),
            queue_index: None,
            preview: None,
            active_slide: None,
            monitors,
            status_notice: None,
        }
    }

    pub fn reload_hymns(&mut self, hymns: Vec<Hymn>) {
        self.hymns = hymns;
        self.search_query.clear();
        self.filtered_indices = (0..self.hymns.len()).collect();
        self.selected_hymn_index = None;
        self.preview = None;
    }

    pub fn set_search_query(&mut self, query: String) {
        self.search_query = query;
        self.selected_hymn_index = None;
        if self.search_query.trim().is_empty() {
            self.filtered_indices = (0..self.hymns.len()).collect();
            self.preview = None;
            return;
        }

        self.filtered_indices = self
            .hymns
            .iter()
            .enumerate()
            .filter(|(_, h)| h.matches_query(&self.search_query))
            .map(|(idx, _)| idx)
            .collect();

        self.preview = self
            .filtered_indices
            .first()
            .and_then(|&idx| self.hymns.get(idx))
            .map(SlideContent::from_hymn);
    }

    pub fn select_hymn(&mut self, hymn_idx: usize) {
        if let Some(hymn) = self.hymns.get(hymn_idx) {
            self.selected_hymn_index = Some(hymn_idx);
            self.preview = Some(SlideContent::from_hymn(hymn));
        }
    }

    pub fn current_selection(&self) -> Option<SlideContent> {
        if let Some(idx) = self.selected_hymn_index
            && let Some(hymn) = self.hymns.get(idx)
        {
            return Some(SlideContent::from_hymn(hymn));
        }
        if !self.search_query.trim().is_empty() {
            return self
                .filtered_indices
                .first()
                .and_then(|&idx| self.hymns.get(idx))
                .map(SlideContent::from_hymn);
        }
        None
    }

    pub fn add_to_queue(&mut self) -> Result<(), &'static str> {
        let Some(entry) = self.current_selection() else {
            return Err("Select or type a hymn to add to the queue first.");
        };
        self.queue.push(entry);
        Ok(())
    }

    pub fn add_hymn_to_queue(&mut self, hymn_idx: usize) {
        if let Some(hymn) = self.hymns.get(hymn_idx) {
            self.queue.push(SlideContent::from_hymn(hymn));
        }
    }

    pub fn move_queue_item_up(&mut self, row: usize) {
        if row == 0 || row >= self.queue.len() {
            return;
        }
        let target = row - 1;
        self.queue.swap(row, target);
        if self.queue_index == Some(row) {
            self.queue_index = Some(target);
        } else if self.queue_index == Some(target) {
            self.queue_index = Some(row);
        }
    }

    pub fn move_queue_item_down(&mut self, row: usize) {
        if row + 1 >= self.queue.len() {
            return;
        }
        let target = row + 1;
        self.queue.swap(row, target);
        if self.queue_index == Some(row) {
            self.queue_index = Some(target);
        } else if self.queue_index == Some(target) {
            self.queue_index = Some(row);
        }
    }

    /// Remove item at `row` from queue. Returns `true` if the active slide should be closed.
    pub fn remove_from_queue(&mut self, row: usize) -> bool {
        if row >= self.queue.len() {
            return false;
        }
        self.queue.remove(row);
        self.preview = None;

        let mut should_close_slide = false;
        if let Some(active_idx) = self.queue_index {
            if active_idx > row {
                self.queue_index = Some(active_idx - 1);
            } else if active_idx == row {
                self.queue_index = None;
                self.active_slide = None;
                should_close_slide = true;
            }
        }
        should_close_slide
    }

    /// Clear the entire queue. Returns `true` if an active slide should be closed.
    pub fn clear_queue(&mut self) -> bool {
        let had_slide = self.active_slide.is_some();
        self.queue.clear();
        self.queue_index = None;
        self.active_slide = None;
        self.preview = None;
        had_slide
    }

    pub fn play_queue_index(&mut self, idx: usize) -> Option<SlideContent> {
        let slide = self.queue.get(idx)?.clone();
        self.queue_index = Some(idx);
        self.active_slide = Some(slide.clone());
        self.preview = Some(slide.clone());
        Some(slide)
    }

    /// Start showing either the first queued item or the current selection.
    pub fn start_presentation(&mut self) -> Result<SlideContent, &'static str> {
        if !self.queue.is_empty()
            && let Some(slide) = self.play_queue_index(0)
        {
            return Ok(slide);
        }
        let Some(slide) = self.current_selection() else {
            return Err("Please select a hymn or type a hymn name/number first.");
        };
        self.active_slide = Some(slide.clone());
        self.preview = Some(slide.clone());
        Ok(slide)
    }

    pub fn stop_presentation(&mut self) {
        self.active_slide = None;
        self.queue_index = None;
    }

    /// Called when the fullscreen slide window closes (either via Stop or externally).
    pub fn on_slide_closed(&mut self) {
        self.active_slide = None;
        self.selected_hymn_index = None;
        self.preview = None;
        self.search_query.clear();
        self.filtered_indices = (0..self.hymns.len()).collect();
    }

    /// Step to the next item in the queue. Returns `Some(slide)` if advancing,
    /// or `None` if we reached the end of the queue (stopping presentation).
    pub fn next_in_queue(&mut self) -> Option<SlideContent> {
        if self.queue.is_empty() {
            return None;
        }
        let next = match self.queue_index {
            Some(idx) => idx + 1,
            None => 0,
        };
        if next >= self.queue.len() {
            self.queue_index = None;
            self.active_slide = None;
            return None;
        }
        self.play_queue_index(next)
    }

    pub fn prev_in_queue(&mut self) -> Option<SlideContent> {
        if self.queue.is_empty() {
            return None;
        }
        let current = self.queue_index?;
        if current == 0 {
            return None;
        }
        self.play_queue_index(current - 1)
    }

    pub fn show_special_page(&mut self, page: SlideContent) -> SlideContent {
        self.preview = Some(page.clone());
        self.active_slide = Some(page.clone());
        page
    }

    pub fn is_presenting(&self) -> bool {
        self.active_slide.is_some()
    }
}
