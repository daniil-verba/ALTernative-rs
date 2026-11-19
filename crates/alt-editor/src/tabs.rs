use egui::Id;

/// The dockable panels of the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Viewport,
    Hierarchy,
    Inspector,
    ContentBrowser,
    Debug,
    ScriptEditor,
}

impl Tab {
    pub const ALL: [Self; 6] = [
        Self::Viewport,
        Self::Hierarchy,
        Self::Inspector,
        Self::ContentBrowser,
        Self::Debug,
        Self::ScriptEditor,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Viewport => "Viewport",
            Self::Hierarchy => "Hierarchy",
            Self::Inspector => "Inspector",
            Self::ContentBrowser => "Content Browser",
            Self::Debug => "Debug",
            Self::ScriptEditor => "Script Editor",
        }
    }

    pub fn id(self) -> Id {
        Id::new(("alt-tab", self.title()))
    }
}
