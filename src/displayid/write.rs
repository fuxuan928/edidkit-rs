use crate::{displayid::DisplayIdExtension, error::EdidError};

pub(crate) fn write_displayid_extension(
    display_id: &DisplayIdExtension,
) -> Result<Vec<u8>, EdidError> {
    if super::parse_displayid_extension(&display_id.raw_block)? != *display_id {
        return Err(EdidError::ValidationError(
            "DisplayID editing is unsupported".into(),
        ));
    }
    Ok(display_id.raw_block.clone())
}
