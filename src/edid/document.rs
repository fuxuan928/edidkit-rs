use crate::{EdidError, base::BaseBlock, cta861::Cta861Extension, displayid::DisplayIdExtension};

#[derive(Debug, Clone, PartialEq)]
pub enum ExtensionBlock {
    Cta861(Cta861Extension),
    DisplayId(DisplayIdExtension),
    Unknown(Vec<u8>),
}

impl ExtensionBlock {
    /// Original bytes for parsed blocks, before typed edits.
    pub fn raw_bytes(&self) -> &[u8] {
        match self {
            Self::Cta861(cta) => &cta.raw_block,
            Self::DisplayId(display_id) => &display_id.raw_block,
            Self::Unknown(bytes) => bytes,
        }
    }
}

/// A complete EDID. The serialized extension count follows `extensions`.
#[derive(Debug, Clone, PartialEq)]
pub struct Edid {
    pub(crate) raw: Vec<u8>,
    pub base: BaseBlock,
    pub extensions: Vec<ExtensionBlock>,
}

impl Edid {
    /// Parse a complete binary EDID. Reject malformed headers, block lengths,
    /// counts, checksums and unsupported layouts within known blocks.
    pub fn parse(data: &[u8]) -> Result<Self, EdidError> {
        super::parse::parse_edid(data)
    }

    /// Snapshot before any edits.
    pub fn original_bytes(&self) -> &[u8] {
        &self.raw
    }

    /// Check that the edited model can be encoded and parsed. This does not
    /// certify a display's electrical capabilities or full VESA conformance.
    pub fn validate(&self) -> Result<(), EdidError> {
        self.to_bytes().map(drop)
    }

    /// Serialize with verified block boundaries and checksums.
    pub fn to_bytes(&self) -> Result<Vec<u8>, EdidError> {
        let bytes = super::write::write_edid(self)?;
        Self::parse(&bytes)?;
        Ok(bytes)
    }
}
