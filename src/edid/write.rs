use crate::{
    base::write_base_block, cta861::write_cta861_extension, displayid::write_displayid_extension,
    error::EdidError,
};

use super::{Edid, ExtensionBlock};

pub(crate) fn write_edid(edid: &Edid) -> Result<Vec<u8>, EdidError> {
    let count = u8::try_from(edid.extensions.len()).map_err(|_| EdidError::InvalidLength)?;
    let mut out = Vec::with_capacity(128 * (1 + edid.extensions.len()));
    out.extend_from_slice(&write_base_block(&edid.base, count)?);

    for extension in &edid.extensions {
        match extension {
            ExtensionBlock::Cta861(cta) => out.extend_from_slice(&write_cta861_extension(cta)?),
            ExtensionBlock::DisplayId(display_id) => {
                out.extend_from_slice(&write_displayid_extension(display_id)?)
            }
            ExtensionBlock::Unknown(bytes) => {
                crate::utils::validate_checksum(bytes, out.len() / 128)?;
                if matches!(bytes[0], 0x02 | 0x70) {
                    return Err(EdidError::ValidationError(
                        "use the typed extension for this tag".into(),
                    ));
                }
                out.extend_from_slice(bytes);
            }
        }
    }

    Ok(out)
}
