use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{
    resources::{ResourceID, TextureID},
    util::{
        Background, Border, BoxSizing, DisplayPosition, Margin, Padding, Size, StyleDisplay,
        StyleTextureCategory, Text, Transform,
    },
};

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub enum StyleTextureType {
    Background,
    Text,
}

#[derive(Clone, PartialEq, Debug)]
pub enum StyleTextureSeed {
    Text(Text),
    Background(Background),
}

#[derive(Clone, PartialEq, Debug)]
pub struct CachedTexture {
    seed: StyleTextureSeed,
    texture_id: TextureID,
}

impl CachedTexture {
    pub fn seed<T: StyleTextureCategory>(&self) -> T {
        T::from_seed(&self.seed)
    }

    pub fn id(&self) -> TextureID {
        self.texture_id
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct TextureCache {
    pub textures: HashMap<StyleTextureType, CachedTexture>,
}

impl TextureCache {
    fn insert(
        &mut self,
        texture_type: StyleTextureType,
        texture_id: TextureID,
        seed: StyleTextureSeed,
    ) {
        self.textures
            .insert(texture_type, CachedTexture { seed, texture_id });
    }

    fn get(&self, texture_type: StyleTextureType) -> Option<CachedTexture> {
        self.textures.get(&texture_type).cloned()
    }

    fn values(&self) -> Vec<CachedTexture> {
        self.textures.values().cloned().collect()
    }
}

impl Default for TextureCache {
    fn default() -> Self {
        Self {
            textures: HashMap::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct ResolvedVisualState {
    pub display: StyleDisplay,
    pub position: DisplayPosition,
    pub box_sizing: BoxSizing,

    pub transform: Transform,
    pub background: Background,
    pub border: Border,
    pub padding: Padding,
    pub margin: Margin,
    pub text: Text,

    pub size: Option<Size>,
    pub inline_size: Size,
    pub timer: Option<Duration>,
    pub timer_start: Option<Instant>,
}

impl Default for ResolvedVisualState {
    fn default() -> Self {
        Self {
            display: StyleDisplay::Block,
            position: DisplayPosition::Static,
            box_sizing: BoxSizing::ContentBox,

            transform: Transform::default(),
            background: Background::default(),
            border: Border::default(),
            padding: Padding::default(),
            margin: Margin::default(),
            text: Text::default(),
            size: None,
            inline_size: Size {
                width: 0,
                height: 0,
            },
            timer: None,
            timer_start: None,
        }
    }
}

impl ResolvedVisualState {
    fn merge(mut self, layer: &UnresolvedVisualState) -> Self {
        let UnresolvedVisualState {
            display,
            box_sizing,
            position,
            transform,
            background,
            border,
            padding,
            margin,
            text,
            size,
            inline_size,
            timer,
            timer_start,
        } = layer;

        if let Some(v) = box_sizing {
            self.box_sizing = *v;
        }
        if let Some(v) = display {
            self.display = *v;
        }
        if let Some(v) = position {
            self.position = *v;
        }
        if let Some(v) = size {
            self.size = *v;
        }
        if let Some(v) = inline_size {
            self.inline_size = *v;
        }

        self.transform.merge(transform);
        self.background.merge(background);
        self.border.merge(border);
        self.padding.merge(padding);
        self.margin.merge(margin);
        self.text.merge(text);

        self.timer = *timer;
        self.timer_start = *timer_start;

        self
    }

    fn normal(normal: &UnresolvedVisualState) -> Self {
        Self::default().merge(normal)
    }

    fn hover(normal: &UnresolvedVisualState, hover: &UnresolvedVisualState) -> Self {
        Self::default().merge(normal).merge(hover)
    }

    fn active(
        normal: &UnresolvedVisualState,
        hover: &UnresolvedVisualState,
        active: &UnresolvedVisualState,
    ) -> Self {
        Self::default().merge(normal).merge(hover).merge(active)
    }
}

#[derive(Clone)]
struct UnresolvedVisualState {
    display: Option<StyleDisplay>,
    box_sizing: Option<BoxSizing>,
    position: Option<DisplayPosition>,

    background: Background,
    border: Border,
    margin: Margin,
    padding: Padding,
    text: Text,
    transform: Transform,

    size: Option<Option<Size>>,
    inline_size: Option<Size>,
    timer: Option<Duration>,
    timer_start: Option<Instant>,
}

impl UnresolvedVisualState {
    fn empty() -> Self {
        Self {
            display: None,
            position: None,
            box_sizing: None,

            transform: Transform::empty(),
            background: Background::empty(),
            border: Border::empty(),
            padding: Padding::empty(),
            margin: Margin::empty(),
            text: Text::empty(),

            size: None,
            inline_size: None,
            timer: None,
            timer_start: None,
        }
    }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub enum StyleVisualState {
    Normal,
    Hover,
    Active,
}

#[derive(Clone)]
pub struct NodeVisual {
    normal: UnresolvedVisualState,
    hover: UnresolvedVisualState,
    active: UnresolvedVisualState,
    current: StyleVisualState,

    pub(crate) texture_cache: HashMap<StyleVisualState, TextureCache>,
    pub(crate) viewport_size: Size,
    pub(crate) document_size: Size,
}

impl NodeVisual {
    pub fn new() -> Self {
        Self {
            normal: UnresolvedVisualState::empty(),
            hover: UnresolvedVisualState::empty(),
            active: UnresolvedVisualState::empty(),
            current: StyleVisualState::Normal,
            texture_cache: HashMap::new(),
            viewport_size: Size {
                width: 0,
                height: 0,
            },
            document_size: Size {
                width: 0,
                height: 0,
            },
        }
    }

    pub fn normal(&self) -> ResolvedVisualState {
        ResolvedVisualState::normal(&self.normal)
    }

    pub fn hover(&self) -> ResolvedVisualState {
        ResolvedVisualState::hover(&self.normal, &self.hover)
    }

    pub fn active(&self) -> ResolvedVisualState {
        ResolvedVisualState::active(&self.normal, &self.hover, &self.active)
    }

    pub fn current_resolved_self_state(&self) -> ResolvedVisualState {
        match self.current {
            StyleVisualState::Normal => self.normal(),
            StyleVisualState::Hover => self.hover(),
            StyleVisualState::Active => self.active(),
        }
    }

    fn current_unresolved_self_state(&mut self) -> &mut UnresolvedVisualState {
        match self.current {
            StyleVisualState::Normal => &mut self.normal,
            StyleVisualState::Hover => &mut self.hover,
            StyleVisualState::Active => &mut self.active,
        }
    }

    fn modify_unresolved_self_state<T>(&mut self, origin: StyleVisualState, mut callback: T)
    where
        T: FnMut(&mut UnresolvedVisualState),
    {
        match origin {
            StyleVisualState::Normal => callback(&mut self.normal),
            StyleVisualState::Hover => callback(&mut self.hover),
            StyleVisualState::Active => callback(&mut self.active),
        }
    }

    /* Textures */
    pub(crate) fn get_all_textures(&self) -> Vec<TextureID> {
        let mut textures = Vec::new();
        for cache in self.texture_cache.values() {
            textures.extend(cache.values().iter().filter_map(|texture| {
                if texture.id() == TextureID::none() {
                    None
                } else {
                    Some(texture.id())
                }
            }));
        }
        textures
    }

    pub(crate) fn set_texture_cache(
        &mut self,
        texture_type: StyleTextureType,
        texture: TextureID,
        state: StyleVisualState,
    ) {
        let seed = match texture_type {
            StyleTextureType::Background => StyleTextureSeed::Background(self.get_background()),
            StyleTextureType::Text => StyleTextureSeed::Text(self.get_text()),
        };
        self.texture_cache
            .entry(state)
            .or_default()
            .insert(texture_type, texture, seed);
    }

    pub fn get_texture_cache(&mut self, texture_type: StyleTextureType) -> Option<CachedTexture> {
        let asd = self
            .texture_cache
            .entry(self.current)
            .or_default()
            .get(texture_type);
        asd
    }

    /* Getter */

    pub fn current_visual_state(&self) -> StyleVisualState {
        self.current
    }

    pub fn get_display(&self) -> StyleDisplay {
        self.current_resolved_self_state().display
    }

    pub fn get_position(&self) -> DisplayPosition {
        self.current_resolved_self_state().position
    }

    pub fn get_transform(&self) -> Transform {
        self.current_resolved_self_state().transform
    }

    pub fn get_background(&self) -> Background {
        self.current_resolved_self_state().background
    }

    pub fn get_padding(&self) -> Padding {
        self.current_resolved_self_state().padding
    }

    pub fn get_border(&self) -> Border {
        self.current_resolved_self_state().border
    }

    pub fn get_margin(&self) -> Margin {
        self.current_resolved_self_state().margin
    }

    pub fn get_text(&self) -> Text {
        self.current_resolved_self_state().text
    }

    pub fn get_inline_size(&self) -> Size {
        self.current_resolved_self_state().inline_size
    }

    pub fn get_current_timer(&self) -> Option<Duration> {
        self.current_resolved_self_state().timer
    }

    pub fn get_current_timer_start(&self) -> Option<Instant> {
        self.current_resolved_self_state().timer_start
    }

    pub fn get_box_sizing(&self) -> BoxSizing {
        self.current_resolved_self_state().box_sizing
    }

    pub fn get_size(&self) -> Option<Size> {
        self.current_resolved_self_state().size
    }

    pub(crate) fn get_content_size(&self, parent_content_size: Option<Size>) -> Size {
        let box_sizing = self.get_box_sizing();
        let transform = self.get_transform();
        let scale_x = transform.get_scale_x().abs();
        let scale_y = transform.get_scale_y().abs();

        let size = self.current_resolved_self_state().size;
        let inline_size = self.get_inline_size();
        let padding = self.get_padding();
        let border = self.get_border();

        let padding_w = padding.get_left() + padding.get_right();
        let padding_h = padding.get_top() + padding.get_bottom();

        let border_w = border.get_left() + border.get_right();
        let border_h = border.get_top() + border.get_bottom();

        let content_size = match self.get_display() {
            StyleDisplay::Block => {
                let parent_size = parent_content_size.unwrap_or(self.document_size);
                let size = size.unwrap_or(Size {
                    width: parent_size.width,
                    height: inline_size.height,
                });
                match box_sizing {
                    BoxSizing::ContentBox => Size {
                        width: size.width,
                        height: size.height,
                    },
                    BoxSizing::BorderBox => Size {
                        width: if border_w + padding_w > parent_size.width {
                            0
                        } else {
                            parent_size.width - padding_w - border_w
                        },
                        height: size.height,
                    },
                }
            }

            StyleDisplay::Inline => match box_sizing {
                BoxSizing::ContentBox => inline_size,
                BoxSizing::BorderBox => Size {
                    width: if border_w + padding_w > inline_size.width {
                        0
                    } else {
                        inline_size.width - padding_w - border_w
                    },
                    height: inline_size.height,
                },
            },

            StyleDisplay::InlineBlock => {
                let size = self.get_size().unwrap_or(Size {
                    width: inline_size.width,
                    height: inline_size.height,
                });
                match box_sizing {
                    BoxSizing::ContentBox => Size {
                        width: size.width,
                        height: size.height,
                    },
                    BoxSizing::BorderBox => Size {
                        width: if border_w + padding_w > inline_size.width {
                            0
                        } else {
                            inline_size.width - padding_w - border_w
                        },
                        height: if border_h + padding_h > inline_size.height {
                            0
                        } else {
                            inline_size.height - padding_h - border_h
                        },
                    },
                }
            }

            StyleDisplay::None => Size {
                width: 0,
                height: 0,
            },
        };
        Size {
            width: (content_size.width as f32 * scale_x).round().abs() as u32,
            height: (content_size.height as f32 * scale_y).round().abs() as u32,
        }
    }

    pub fn get_padding_size(&self, content_size: Size) -> Size {
        let scale_x = self.get_transform().get_scale_x();
        let scale_y = self.get_transform().get_scale_y();

        let padding = self.get_padding();
        let padding_width = ((padding.get_left() + padding.get_right()) as f32 * scale_x) as u32;
        let padding_height = ((padding.get_top() + padding.get_bottom()) as f32 * scale_y) as u32;

        Size {
            width: content_size.width + padding_width,
            height: content_size.height + padding_height,
        }
    }

    pub fn get_border_size(&self, padding_size: Size) -> Size {
        let scale_x = self.get_transform().get_scale_x();
        let scale_y = self.get_transform().get_scale_y();

        let border = self.get_border();
        let border_width = ((border.get_left() + border.get_right()) as f32 * scale_x) as u32;
        let border_height = ((border.get_top() + border.get_bottom()) as f32 * scale_y) as u32;

        Size {
            width: padding_size.width + border_width,
            height: padding_size.height + border_height,
        }
    }

    pub fn get_margin_box(&self, border_size: Size) -> Size {
        let scale_x = self.get_transform().get_scale_x();
        let scale_y = self.get_transform().get_scale_y();

        let margin = self.get_margin();
        let margin_width = ((margin.get_left() + margin.get_right()) as f32 * scale_x) as u32;
        let margin_height = ((margin.get_top() + margin.get_bottom()) as f32 * scale_y) as u32;

        Size {
            width: border_size.width + margin_width,
            height: border_size.height + margin_height,
        }
    }
    /* Setter */

    pub fn set_display(&mut self, display: StyleDisplay, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.display = Some(display);
        });
    }

    pub fn set_position(&mut self, position: DisplayPosition, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.position = Some(position);
        });
    }

    pub fn set_transform(&mut self, transform: Transform, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.transform = transform.clone();
        });
    }

    pub fn set_background(&mut self, background: Background, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.background = background.clone();
        });
    }

    pub fn set_border(&mut self, border: Border, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.border = border.clone();
        });
    }

    pub fn set_padding(&mut self, padding: Padding, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.padding = padding.clone();
        });
    }

    pub fn set_margin(&mut self, margin: Margin, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.margin = margin.clone();
        });
    }

    pub fn set_text(&mut self, text: Text, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, move |state| {
            state.text = text.clone();
        });
    }

    pub fn set_size(&mut self, size: Option<Size>, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.size = Some(size);
        });
    }

    pub fn set_box_sizing(&mut self, sizing: BoxSizing, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.box_sizing = Some(sizing);
        });
    }

    pub fn set_inline_size(&mut self, size: Size, origin: StyleVisualState) {
        self.modify_unresolved_self_state(origin, |state| {
            state.inline_size = Some(size);
        });
    }

    pub fn wait(&mut self, ms: u64) {
        self.current_unresolved_self_state().timer = Some(Duration::from_millis(ms));
        self.current_unresolved_self_state().timer_start = Some(Instant::now());
    }

    /* State Change */

    pub(crate) fn set_normal(&mut self) {
        self.current = StyleVisualState::Normal;
    }

    pub(crate) fn set_hover(&mut self) {
        self.current = StyleVisualState::Hover;
    }

    pub(crate) fn set_active(&mut self) {
        self.current = StyleVisualState::Active;
    }

    pub(crate) fn clear_current_state_timer(&mut self) {
        self.current_unresolved_self_state().timer = None;
        self.current_unresolved_self_state().timer_start = None;
    }

    pub(crate) fn clear_normal_timer(&mut self) {
        self.normal.timer = None;
        self.normal.timer_start = None;
    }

    pub(crate) fn clear_hover_timer(&mut self) {
        self.hover.timer = None;
        self.hover.timer_start = None;
    }

    pub(crate) fn clear_active_timer(&mut self) {
        self.active.timer = None;
        self.active.timer_start = None;
    }
}
