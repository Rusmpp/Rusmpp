//! SAR extra components.

/// Errors that can occur when creating a [`SarSegment`].
#[derive(Debug, thiserror::Error)]
pub enum SarSegmentError {
    /// The total number of parts is zero.
    #[error("Total parts cannot be zero")]
    TotalPartsZero,
    /// The part number is zero.
    #[error("Part number cannot be zero")]
    PartNumberZero,
    /// The part number exceeds the total number of parts.
    #[error("Part number {part_number} exceeds total parts {total_parts}")]
    PartNumberExceedsTotalParts { part_number: u8, total_parts: u8 },
}

/// SAR Segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SarSegment {
    /// Reference number for the SAR concatenated message.
    reference: u16,
    /// Total number of parts in SAR the concatenated message.
    total_parts: u8,
    /// Part number of this message.
    part_number: u8,
}

impl Default for SarSegment {
    fn default() -> Self {
        Self {
            reference: 0,
            total_parts: 1,
            part_number: 1,
        }
    }
}

impl SarSegment {
    /// Creates a new [`SarSegment`].
    ///
    /// # Returns
    ///
    /// - `Ok(Self)` if the invariants are satisfied.
    /// - `Err(SarSegmentError)` if any invariant is violated.
    pub const fn new(
        reference: u16,
        total_parts: u8,
        part_number: u8,
    ) -> Result<Self, SarSegmentError> {
        Self::new_unchecked(reference, total_parts, part_number).assert()
    }

    /// Asserts the invariants of the UDH.
    ///
    /// # Returns
    ///
    /// - `Ok(Self)` if the invariants are satisfied.
    /// - `Err(SarSegmentError)` if any invariant is violated.
    const fn assert(self) -> Result<Self, SarSegmentError> {
        if self.total_parts == 0 {
            return Err(SarSegmentError::TotalPartsZero);
        }

        if self.part_number == 0 {
            return Err(SarSegmentError::PartNumberZero);
        }

        if self.part_number > self.total_parts {
            return Err(SarSegmentError::PartNumberExceedsTotalParts {
                part_number: self.part_number,
                total_parts: self.total_parts,
            });
        }

        Ok(self)
    }

    /// Creates a new [`SarSegment`] without checking invariants.
    pub const fn new_unchecked(reference: u16, total_parts: u8, part_number: u8) -> Self {
        Self {
            reference,
            total_parts,
            part_number,
        }
    }

    /// Returns the reference number.
    pub const fn reference(&self) -> u16 {
        self.reference
    }

    /// Returns the total number of parts.
    pub const fn total_parts(&self) -> u8 {
        self.total_parts
    }

    /// Returns the part number.
    pub const fn part_number(&self) -> u8 {
        self.part_number
    }

    /// Returns `true` if the [`SarSegment`] is the first part of the multipart message.
    pub const fn is_first(&self) -> bool {
        self.part_number == 1
    }

    /// Returns `true` if the [`SarSegment`] is the last part of the multipart message.
    pub const fn is_last(&self) -> bool {
        self.part_number == self.total_parts
    }
}
