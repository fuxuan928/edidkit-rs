use crate::{
    base::{BaseBlock, descriptor::write_descriptor},
    error::EdidError,
    utils::{encode_manufacturer_id, fix_checksum},
};

pub(crate) fn write_base_block(
    base: &BaseBlock,
    extension_count: u8,
) -> Result<[u8; 128], EdidError> {
    let mut block = base.raw_block;

    let manufacturer_id = encode_manufacturer_id(&base.manufacturer_id.0)?;
    block[8..10].copy_from_slice(&manufacturer_id);
    block[10..12].copy_from_slice(&base.product_code.to_le_bytes());
    block[12..16].copy_from_slice(&base.serial_number.to_le_bytes());
    block[16..18].copy_from_slice(&base.manufacture_date.encode(&base.version)?);
    block[18] = base.version.major;
    block[19] = base.version.minor;
    if super::parse::parse_video_input_definition(&base.version, block[20])
        != base.video_input_definition
    {
        block[20] = write_video_input_definition(base);
        if super::parse::parse_video_input_definition(&base.version, block[20])
            != base.video_input_definition
        {
            return Err(EdidError::ValidationError(
                "video input cannot be encoded for this revision".into(),
            ));
        }
    }
    block[21..23].copy_from_slice(&base.size_cm);
    block[126] = extension_count;

    for (slot, descriptor) in block[54..126]
        .as_chunks_mut::<18>()
        .0
        .iter_mut()
        .zip(&base.descriptors)
    {
        // Preserve vendor padding, terminators and unused slots on unedited descriptors.
        if super::descriptor::parse_descriptor(slot)? != *descriptor {
            *slot = write_descriptor(descriptor)?;
        }
    }

    fix_checksum(&mut block);
    Ok(block)
}

fn write_video_input_definition(base: &BaseBlock) -> u8 {
    match &base.video_input_definition {
        crate::base::VideoInputDefinition::Analog(input) => {
            (base.raw_block[20] & 0x70)
                | (u8::from(input.separate_sync_supported) << 3)
                | (u8::from(input.composite_sync_on_hsync_supported) << 2)
                | (u8::from(input.composite_sync_on_green_supported) << 1)
                | u8::from(input.serration_supported)
        }
        crate::base::VideoInputDefinition::Digital(input) => {
            let mut value = 0x80;
            if base.version.major > 1 || (base.version.major == 1 && base.version.minor >= 4) {
                value |= match input.color_bit_depth {
                    Some(6) => 1 << 4,
                    Some(8) => 2 << 4,
                    Some(10) => 3 << 4,
                    Some(12) => 4 << 4,
                    Some(14) => 5 << 4,
                    Some(16) => 6 << 4,
                    _ => 0,
                };
                value |= input.interface.unwrap_or(0) & 0x0f;
            } else if input.dfp_1x_compatible {
                value |= 0x01;
            }
            value
        }
    }
}
