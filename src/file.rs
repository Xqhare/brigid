use std::path::{Path, PathBuf};

use crate::content::Content;

/// Represents the type of data stored in a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    /// XFF format
    Xff,
    /// CSV format
    Csv,
    /// JSON format
    Json,
    /// TOML format
    Toml,
    /// Binary data
    Data,
    /// Markdown format
    Markdown,
}

/// Represents a file in the Brigid structure.
#[expect(
    clippy::field_scoped_visibility_modifiers,
    reason = "Intended for internal use"
)]
pub struct BrigidFile {
    pub(crate) default_content: Option<Content>,
    pub(crate) data_type: Option<DataType>,
    pub(crate) name: String,
    pub(crate) path: Option<PathBuf>,
    pub(crate) fallback: bool,
    pub(crate) fallback_path: Option<PathBuf>,
}

impl BrigidFile {
    /// Create a new `BrigidFile` with the specified name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the file.
    ///
    /// # Returns
    ///
    /// A new `BrigidFile` instance.
    #[must_use]
    pub fn new(name: &str) -> Self {
        let mut file = Self {
            default_content: None,
            name: name.to_string(),
            fallback: false,
            fallback_path: None,
            data_type: None,
            path: None,
        };
        file.try_infer_data_type();
        file
    }
    #[expect(
        clippy::else_if_without_else,
        reason = "Infering data type, implicit return"
    )]
    fn try_infer_data_type(&mut self) {
        if self.data_type.is_some() {
            return;
        }
        if Path::new(&self.name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            self.data_type = Some(DataType::Json);
        } else if Path::new(&self.name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
        {
            self.data_type = Some(DataType::Csv);
        } else if Path::new(&self.name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xff"))
        {
            self.data_type = Some(DataType::Xff);
        }
    }
    /// Set the default content and infer the data type.
    ///
    /// # Arguments
    ///
    /// * `content` - The `Content` to set as default.
    ///
    /// # Returns
    ///
    /// The `BrigidFile` instance.
    pub fn with_default_content(&mut self, content: Content) -> &mut Self {
        match content {
            Content::XFF(_) => self.data_type = Some(DataType::Xff),
            Content::CSV(_) => self.data_type = Some(DataType::Csv),
            Content::JSON(_) => self.data_type = Some(DataType::Json),
            Content::TOML(_) => self.data_type = Some(DataType::Toml),
            Content::MARKDOWN(_) => self.data_type = Some(DataType::Markdown),
            Content::DATA(_) => self.data_type = Some(DataType::Data),
        }
        self.default_content = Some(content);
        self
    }
    /// Enable fallback to default content if the file is missing or corrupted.
    ///
    /// Only has an effect if `content` was set using `with_default_content`.
    ///
    /// # Returns
    ///
    /// The `BrigidFile` instance.
    pub fn with_fallback(&mut self) -> &mut Self {
        if self.default_content.is_some() {
            self.fallback = true;
        }
        self
    }
    /// Set a fallback path for this file.
    ///
    /// # Arguments
    ///
    /// * `path` - The path to the fallback file.
    ///
    /// # Returns
    ///
    /// The `BrigidFile` instance.
    pub fn with_fallback_path<P>(&mut self, path: P) -> &mut Self
    where
        P: Into<PathBuf>,
    {
        self.fallback_path = Some(path.into());
        self
    }
}
