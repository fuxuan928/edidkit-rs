use crate::{
    Edid,
    base::{Descriptor, ManufactureDate},
    error::EdidError,
    utils::{encode_manufacturer_id, validate_descriptor_text},
};

/// The display's base-block identity. Timing and transport capabilities are
/// independent of the identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayIdentity {
    pub product: Product,
    pub manufacture_date: ManufactureDate,
    /// Physical width and height in millimeters, if known.
    pub size_mm: Option<(u16, u16)>,
}

/// A product-oriented view of the editable EDID identity fields.
///
/// This type is intended for serde-like workflows:
/// read a snapshot with [`Edid::product`], modify fields, then write it back
/// with [`Edid::set_product`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    /// Three-letter uppercase manufacturer ID.
    pub manufacturer_id: String,
    /// Product code stored in the base block.
    pub product_code: u16,
    /// 32-bit serial number stored in the base block.
    pub serial_number: u32,
    /// Optional monitor name descriptor.
    pub monitor_name: Option<String>,
    /// Optional monitor serial descriptor.
    pub monitor_serial: Option<String>,
}

impl Edid {
    /// Prefer the first detailed timing's millimeter dimensions over rounded centimeters.
    pub fn identity(&self) -> DisplayIdentity {
        let [width, height] = self.base.size_cm;
        let size_mm = self
            .base
            .descriptors
            .iter()
            .find_map(|descriptor| match descriptor {
                Descriptor::DetailedTiming(t)
                    if t.image_width_mm != 0 && t.image_height_mm != 0 =>
                {
                    Some((t.image_width_mm, t.image_height_mm))
                }
                _ => None,
            })
            .or_else(|| {
                (width != 0 && height != 0)
                    .then_some((u16::from(width) * 10, u16::from(height) * 10))
            });
        DisplayIdentity {
            product: self.product(),
            manufacture_date: self.base.manufacture_date.clone(),
            size_mm,
        }
    }

    /// Apply the complete identity atomically. Changing size updates base-block
    /// detailed timings and rounded centimeters, leaving extensions untouched.
    pub fn set_identity(&mut self, identity: &DisplayIdentity) -> Result<(), EdidError> {
        identity.manufacture_date.encode(&self.base.version)?;
        let resize = identity.size_mm != self.identity().size_mm;
        let (width, height) = identity.size_mm.unwrap_or_default();
        if resize && identity.size_mm.is_some() {
            if !(5..=2554).contains(&width) || !(5..=2554).contains(&height) {
                return Err(EdidError::ValidationError(
                    "display dimensions must round to 1..255 cm".into(),
                ));
            }
            if (width % 10 != 0 || height % 10 != 0)
                && !self
                    .base
                    .descriptors
                    .iter()
                    .any(|d| matches!(d, Descriptor::DetailedTiming(_)))
            {
                return Err(EdidError::ValidationError(
                    "millimeter precision requires a detailed timing".into(),
                ));
            }
        }
        self.set_product(&identity.product)?;
        self.base.manufacture_date = identity.manufacture_date.clone();
        if resize {
            self.base.size_cm = [((width + 5) / 10) as u8, ((height + 5) / 10) as u8];
            for descriptor in &mut self.base.descriptors {
                if let Descriptor::DetailedTiming(timing) = descriptor {
                    timing.image_width_mm = width;
                    timing.image_height_mm = height;
                }
            }
        }
        Ok(())
    }

    /// Updates only the base block product code.
    pub fn set_product_code(&mut self, code: u16) {
        self.base.product_code = code;
    }

    /// Returns a product-oriented snapshot of the editable identity fields.
    pub fn product(&self) -> Product {
        Product {
            manufacturer_id: self.base.manufacturer_id.0.clone(),
            product_code: self.base.product_code,
            serial_number: self.base.serial_number,
            monitor_name: descriptor_text(&self.base.descriptors, DescriptorKind::MonitorName),
            monitor_serial: descriptor_text(&self.base.descriptors, DescriptorKind::MonitorSerial),
        }
    }

    /// Returns the current monitor name descriptor, if present.
    pub fn monitor_name(&self) -> Option<&str> {
        descriptor_text_ref(&self.base.descriptors, DescriptorKind::MonitorName)
    }

    /// Returns the current monitor serial descriptor, if present.
    pub fn monitor_serial(&self) -> Option<&str> {
        descriptor_text_ref(&self.base.descriptors, DescriptorKind::MonitorSerial)
    }

    /// Applies a product-oriented snapshot back onto the EDID model.
    ///
    /// Base block identity fields are overwritten directly. Optional text
    /// descriptors are updated in place, inserted into an unused descriptor
    /// slot, or removed when set to `None`.
    pub fn set_product(&mut self, product: &Product) -> Result<(), EdidError> {
        encode_manufacturer_id(&product.manufacturer_id)?;
        let mut slots = self.base.descriptors.clone();
        // A removal may free the only slot available for an insertion.
        let mut edits = [
            (DescriptorKind::MonitorName, product.monitor_name.as_deref()),
            (
                DescriptorKind::MonitorSerial,
                product.monitor_serial.as_deref(),
            ),
        ];
        edits.sort_by_key(|(_, text)| text.is_some());
        for (kind, value) in edits {
            set_text_descriptor(&mut slots, kind, value)?;
        }
        self.base
            .manufacturer_id
            .0
            .clone_from(&product.manufacturer_id);
        self.base.product_code = product.product_code;
        self.base.serial_number = product.serial_number;
        self.base.descriptors = slots;
        Ok(())
    }

    /// Sets the monitor name descriptor.
    ///
    /// If the descriptor already exists it is updated in place. Otherwise an
    /// unused base descriptor slot is reused.
    pub fn set_monitor_name(&mut self, name: &str) -> Result<(), EdidError> {
        set_text_descriptor(
            &mut self.base.descriptors,
            DescriptorKind::MonitorName,
            Some(name),
        )
    }

    /// Sets the monitor serial descriptor.
    ///
    /// If the descriptor already exists it is updated in place. Otherwise an
    /// unused base descriptor slot is reused.
    pub fn set_monitor_serial(&mut self, serial: &str) -> Result<(), EdidError> {
        set_text_descriptor(
            &mut self.base.descriptors,
            DescriptorKind::MonitorSerial,
            Some(serial),
        )
    }
}

#[derive(Clone, Copy)]
enum DescriptorKind {
    MonitorName,
    MonitorSerial,
}

fn descriptor_text(descriptors: &[Descriptor], kind: DescriptorKind) -> Option<String> {
    descriptor_text_ref(descriptors, kind).map(str::to_owned)
}

fn descriptor_text_ref(descriptors: &[Descriptor], kind: DescriptorKind) -> Option<&str> {
    descriptors
        .iter()
        .find_map(|descriptor| match (kind, descriptor) {
            (DescriptorKind::MonitorName, Descriptor::MonitorName(text)) => Some(text.as_str()),
            (DescriptorKind::MonitorSerial, Descriptor::MonitorSerial(text)) => Some(text.as_str()),
            _ => None,
        })
}

fn set_text_descriptor(
    descriptors: &mut [Descriptor; 4],
    kind: DescriptorKind,
    value: Option<&str>,
) -> Result<(), EdidError> {
    let index = descriptors.iter().position(|descriptor| {
        matches!(
            (kind, descriptor),
            (DescriptorKind::MonitorName, Descriptor::MonitorName(_))
                | (DescriptorKind::MonitorSerial, Descriptor::MonitorSerial(_))
        )
    });

    match value {
        Some(text) => {
            validate_descriptor_text(text)?;
            if let Some(index) = index {
                descriptors[index] = make_text_descriptor(kind, text);
                return Ok(());
            }
            if let Some(index) = descriptors
                .iter()
                .position(|descriptor| matches!(descriptor, Descriptor::Unused))
            {
                descriptors[index] = make_text_descriptor(kind, text);
                return Ok(());
            }
            Err(EdidError::ValidationError(format!(
                "{} descriptor cannot be added because all four descriptor slots are in use",
                descriptor_label(kind)
            )))
        }
        None => {
            if let Some(index) = index {
                descriptors[index] = Descriptor::Unused;
            }
            Ok(())
        }
    }
}

fn make_text_descriptor(kind: DescriptorKind, text: &str) -> Descriptor {
    match kind {
        DescriptorKind::MonitorName => Descriptor::MonitorName(text.to_owned()),
        DescriptorKind::MonitorSerial => Descriptor::MonitorSerial(text.to_owned()),
    }
}

fn descriptor_label(kind: DescriptorKind) -> &'static str {
    match kind {
        DescriptorKind::MonitorName => "monitor name",
        DescriptorKind::MonitorSerial => "monitor serial",
    }
}
