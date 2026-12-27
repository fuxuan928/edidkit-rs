use crate::{
    cta861::{Cta861Extension, DataBlock, VendorBlock},
    error::EdidError,
    utils::fix_checksum,
};

pub(crate) fn write_cta861_extension(cta: &Cta861Extension) -> Result<Vec<u8>, EdidError> {
    let data_block_bytes = serialize_data_blocks(&cta.data_blocks)?;

    if data_block_bytes.len() > 123 {
        return Err(EdidError::ValidationError(
            "CTA-861 data blocks exceed 123-byte payload budget".to_owned(),
        ));
    }

    let old_offset = usize::from(cta.raw_block[2]);
    let trailing = &cta.raw_block[old_offset.max(4)..127];
    // Padding can be reclaimed; a timing ending in zero bytes is still 18 bytes.
    let used = trailing
        .chunks(18)
        .enumerate()
        .rev()
        .find(|(_, chunk)| chunk.iter().any(|&byte| byte != 0))
        .map_or(0, |(index, chunk)| index * 18 + chunk.len());
    let new_offset = 4 + data_block_bytes.len();
    if new_offset + used > 127 {
        return Err(EdidError::ValidationError(
            "CTA data blocks would displace detailed timings".into(),
        ));
    }

    let mut block = vec![0_u8; 128];

    block[0] = 0x02;
    block[1] = cta.revision;
    block[2] = if old_offset == 0 && data_block_bytes.is_empty() {
        0
    } else {
        new_offset as u8
    };
    block[3] = cta.flags;
    block[4..new_offset].copy_from_slice(&data_block_bytes);

    block[new_offset..new_offset + used].copy_from_slice(&trailing[..used]);

    fix_checksum(&mut block);
    Ok(block)
}

fn serialize_data_blocks(blocks: &[DataBlock]) -> Result<Vec<u8>, EdidError> {
    let mut out = Vec::new();

    for block in blocks {
        let (tag, payload) = serialize_data_block(block)?;
        if payload.len() > 0x1f {
            return Err(EdidError::ValidationError(format!(
                "CTA data block payload exceeds 31-byte limit for tag {}",
                tag
            )));
        }

        out.push((tag << 5) | payload.len() as u8);
        out.extend_from_slice(&payload);
    }

    Ok(out)
}

fn serialize_data_block(block: &DataBlock) -> Result<(u8, Vec<u8>), EdidError> {
    match block {
        DataBlock::Video(video) => Ok((0x02, video.vic_codes.clone())),
        DataBlock::Audio(audio) => {
            let payload = audio
                .short_audio_descriptors
                .iter()
                .flat_map(|descriptor| descriptor.iter().copied())
                .collect();
            Ok((0x01, payload))
        }
        DataBlock::Vendor(vendor) => Ok((0x03, serialize_vendor_block(vendor))),
        DataBlock::SpeakerAllocation(block) => Ok((0x04, block.bytes.clone())),
        DataBlock::HdrStaticMetadata(block) => {
            if (block.desired_content_max_frame_average_luminance.is_some()
                && block.desired_content_max_luminance.is_none())
                || (block.desired_content_min_luminance.is_some()
                    && block.desired_content_max_frame_average_luminance.is_none())
            {
                return Err(EdidError::ValidationError(
                    "HDR luminance fields must be consecutive".into(),
                ));
            }
            let mut payload = vec![
                0x06,
                block.electro_optical_transfer_functions,
                block.static_metadata_descriptors,
            ];
            if let Some(value) = block.desired_content_max_luminance {
                payload.push(value);
            }
            if let Some(value) = block.desired_content_max_frame_average_luminance {
                payload.push(value);
            }
            if let Some(value) = block.desired_content_min_luminance {
                payload.push(value);
            }
            Ok((0x07, payload))
        }
        DataBlock::Extended(block) => {
            let mut payload = Vec::with_capacity(1 + block.payload.len());
            payload.push(block.extended_tag);
            payload.extend_from_slice(&block.payload);
            Ok((0x07, payload))
        }
        DataBlock::Unknown { tag, payload } if *tag <= 0x07 => Ok((*tag, payload.clone())),
        DataBlock::Unknown { tag, .. } => Err(EdidError::ValidationError(format!(
            "CTA data block tag {} is out of range",
            tag
        ))),
    }
}

fn serialize_vendor_block(vendor: &VendorBlock) -> Vec<u8> {
    let mut payload = Vec::with_capacity(3 + vendor.payload.len());
    payload.extend_from_slice(&vendor.oui);
    payload.extend_from_slice(&vendor.payload);
    payload
}
