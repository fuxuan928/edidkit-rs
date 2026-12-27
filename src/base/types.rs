use super::Descriptor;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManufacturerId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManufactureDate {
    pub week: u8,
    pub year: u16,
}

impl ManufactureDate {
    pub(crate) fn encode(&self, version: &EdidVersion) -> Result<[u8; 2], crate::EdidError> {
        let model_year = self.week == 255 && (version.major, version.minor) >= (1, 4);
        if !(1990..=2245).contains(&self.year) || (self.week > 53 && !model_year) {
            return Err(crate::EdidError::ValidationError(
                "invalid manufacture year or week for this EDID revision".into(),
            ));
        }
        Ok([self.week, (self.year - 1990) as u8])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdidVersion {
    pub major: u8,
    pub minor: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalogVideoInput {
    pub separate_sync_supported: bool,
    pub composite_sync_on_hsync_supported: bool,
    pub composite_sync_on_green_supported: bool,
    pub serration_supported: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigitalVideoInput {
    pub dfp_1x_compatible: bool,
    pub color_bit_depth: Option<u8>,
    pub interface: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoInputDefinition {
    Analog(AnalogVideoInput),
    Digital(DigitalVideoInput),
}

#[derive(Debug, Clone, PartialEq)]
pub struct BaseBlock {
    pub manufacturer_id: ManufacturerId,
    pub product_code: u16,
    pub serial_number: u32,
    pub manufacture_date: ManufactureDate,
    pub version: EdidVersion,
    pub video_input_definition: VideoInputDefinition,
    pub(crate) size_cm: [u8; 2],
    /// The four descriptor slots stored in the base EDID block.
    ///
    /// Empty on-wire slots are represented as [`Descriptor::Unused`].
    pub descriptors: [Descriptor; 4],
    pub(crate) raw_block: [u8; 128],
}
