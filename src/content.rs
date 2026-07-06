use std::path::Path;

use athena::XffValue;
use mawu::{MawuContents, mawu_value::MawuValue};
use nabu::Data;
use nemesis::NemesisError;

use crate::error::BrigidResult;

/// Represents the different content types that Brigid can handle
#[derive(Debug, Clone)]
pub enum Content {
    /// CSV content stored as a `XffValue`
    CSV(XffValue),
    /// XFF content stored as a `XffValue`
    XFF(XffValue),
    /// JSON content stored as a `XffValue`
    JSON(XffValue),
    /// TOML content stored as a `XffValue`
    TOML(XffValue),
    /// Markdown content, stored as a string returned as a `XffValue`
    MARKDOWN(String),
    /// Binary data for general use, stored as a `Vec<u8>` returned as a `XffValue`
    DATA(Vec<u8>),
}

impl Content {
    /// Convert the content into an `XffValue`.
    ///
    /// # Returns
    ///
    /// The `XffValue` representation of the content.
    #[must_use]
    #[inline]
    pub fn into_xff(self) -> XffValue {
        match self {
            Content::CSV(xff) | Content::XFF(xff) | Content::JSON(xff) | Content::TOML(xff) => xff,
            Content::DATA(data) => XffValue::Data(Data::from(data)),
            Content::MARKDOWN(markdown) => XffValue::from(markdown),
        }
    }
    /// Save the content to the specified path.
    ///
    /// # Arguments
    ///
    /// * `path` - The path where the content should be saved.
    ///
    /// # Returns
    ///
    /// A `BrigidResult` indicating success or failure.
    ///
    /// # Errors
    ///
    /// Returns a `BrigidError::Mawu` or `BrigidError::Nabu` if the file cannot be saved.
    pub fn save(self, path: &Path) -> BrigidResult<()> {
        match self {
            Content::CSV(xff) => {
                let mawu_val = if let XffValue::Array(rows) = xff {
                    let mut csv_rows = Vec::new();
                    for row in rows {
                        if let XffValue::Array(cols) = row {
                            csv_rows.push(cols.into_vec());
                        } else {
                            csv_rows.push(vec![row]);
                        }
                    }
                    MawuValue::CSVArray(csv_rows)
                } else {
                    MawuValue::CSVArray(vec![vec![xff]])
                };
                let contents = MawuContents::Csv(mawu_val);
                mawu::write(path, contents)
            }
            Content::XFF(xff) => nabu::serde::write(path, xff),
            Content::JSON(xff) => {
                let contents = MawuContents::Json(xff);
                mawu::write_pretty(path, contents, 2)
            }
            Content::TOML(xff) => {
                let contents = MawuContents::Toml(xff);
                mawu::write(path, contents)
            }
            Content::DATA(data) => match std::fs::write(path, data) {
                Ok(()) => Ok(()),
                Err(e) => Err(NemesisError::new("brigid::content::save", e)
                    .add_ctx("Tried to save general data")
                    .add_ctx(format!("Target Path: {}", path.display()))),
            },
            Content::MARKDOWN(markdown) => match std::fs::write(path, markdown) {
                Ok(()) => Ok(()),
                Err(e) => Err(NemesisError::new("brigid::content::save", e)
                    .add_ctx("Tried to save markdown")
                    .add_ctx(format!("Target Path: {}", path.display()))),
            },
        }
    }
}
