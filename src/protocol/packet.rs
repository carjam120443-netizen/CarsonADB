use std::fmt;

pub const HEADER_LENGTH: usize = 24;
pub const MAX_PAYLOAD_LENGTH: usize = 1024 * 1024;

/// ADB command identifiers are four ASCII bytes interpreted as a little-endian u32.
pub const fn command_id(bytes: [u8; 4]) -> u32 {
    u32::from_le_bytes(bytes)
}

pub const CNXN: u32 = command_id(*b"CNXN");
pub const AUTH: u32 = command_id(*b"AUTH");
pub const OPEN: u32 = command_id(*b"OPEN");
pub const OKAY: u32 = command_id(*b"OKAY");
pub const CLSE: u32 = command_id(*b"CLSE");
pub const WRTE: u32 = command_id(*b"WRTE");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbHeader {
    pub command: u32,
    pub arg0: u32,
    pub arg1: u32,
    pub data_length: u32,
    pub data_checksum: u32,
    pub magic: u32,
}

impl AdbHeader {
    pub fn new(command: u32, arg0: u32, arg1: u32, payload: &[u8]) -> Result<Self, PacketError> {
        if payload.len() > MAX_PAYLOAD_LENGTH {
            return Err(PacketError::PayloadTooLarge(payload.len()));
        }

        Ok(Self {
            command,
            arg0,
            arg1,
            data_length: payload.len() as u32,
            data_checksum: checksum(payload),
            magic: command ^ u32::MAX,
        })
    }

    pub fn encode(&self) -> [u8; HEADER_LENGTH] {
        let mut bytes = [0_u8; HEADER_LENGTH];
        let fields = [
            self.command,
            self.arg0,
            self.arg1,
            self.data_length,
            self.data_checksum,
            self.magic,
        ];

        for (index, field) in fields.iter().enumerate() {
            let start = index * 4;
            bytes[start..start + 4].copy_from_slice(&field.to_le_bytes());
        }

        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, PacketError> {
        if bytes.len() != HEADER_LENGTH {
            return Err(PacketError::InvalidHeaderLength(bytes.len()));
        }

        let read = |offset: usize| {
            u32::from_le_bytes(
                bytes[offset..offset + 4]
                    .try_into()
                    .expect("four-byte field"),
            )
        };

        let header = Self {
            command: read(0),
            arg0: read(4),
            arg1: read(8),
            data_length: read(12),
            data_checksum: read(16),
            magic: read(20),
        };

        if header.magic != (header.command ^ u32::MAX) {
            return Err(PacketError::InvalidMagic);
        }

        if header.data_length as usize > MAX_PAYLOAD_LENGTH {
            return Err(PacketError::PayloadTooLarge(header.data_length as usize));
        }

        Ok(header)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbPacket {
    pub header: AdbHeader,
    pub payload: Vec<u8>,
}

impl AdbPacket {
    pub fn new(command: u32, arg0: u32, arg1: u32, payload: Vec<u8>) -> Result<Self, PacketError> {
        let header = AdbHeader::new(command, arg0, arg1, &payload)?;
        Ok(Self { header, payload })
    }

    pub fn encode(&self) -> Result<Vec<u8>, PacketError> {
        if self.payload.len() != self.header.data_length as usize {
            return Err(PacketError::PayloadLengthMismatch {
                declared: self.header.data_length as usize,
                actual: self.payload.len(),
            });
        }

        if checksum(&self.payload) != self.header.data_checksum {
            return Err(PacketError::ChecksumMismatch);
        }

        let mut output = Vec::with_capacity(HEADER_LENGTH + self.payload.len());
        output.extend_from_slice(&self.header.encode());
        output.extend_from_slice(&self.payload);
        Ok(output)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, PacketError> {
        if bytes.len() < HEADER_LENGTH {
            return Err(PacketError::InvalidHeaderLength(bytes.len()));
        }

        let header = AdbHeader::decode(&bytes[..HEADER_LENGTH])?;
        let payload = &bytes[HEADER_LENGTH..];

        if payload.len() != header.data_length as usize {
            return Err(PacketError::PayloadLengthMismatch {
                declared: header.data_length as usize,
                actual: payload.len(),
            });
        }

        if checksum(payload) != header.data_checksum {
            return Err(PacketError::ChecksumMismatch);
        }

        Ok(Self {
            header,
            payload: payload.to_vec(),
        })
    }
}

fn checksum(payload: &[u8]) -> u32 {
    payload.iter().map(|byte| u32::from(*byte)).sum()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PacketError {
    InvalidHeaderLength(usize),
    InvalidMagic,
    PayloadTooLarge(usize),
    PayloadLengthMismatch { declared: usize, actual: usize },
    ChecksumMismatch,
}

impl fmt::Display for PacketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHeaderLength(length) => {
                write!(formatter, "invalid ADB header length: {length} bytes")
            }
            Self::InvalidMagic => write!(formatter, "ADB packet magic value is invalid"),
            Self::PayloadTooLarge(length) => {
                write!(formatter, "ADB payload is too large: {length} bytes")
            }
            Self::PayloadLengthMismatch { declared, actual } => write!(
                formatter,
                "ADB payload length mismatch: header says {declared}, received {actual}"
            ),
            Self::ChecksumMismatch => write!(formatter, "ADB payload checksum does not match"),
        }
    }
}

impl std::error::Error for PacketError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_round_trips() {
        let packet = AdbPacket::new(CNXN, 0x0100_0000, 0, b"host::carsonadb".to_vec())
            .expect("packet should be valid");

        let encoded = packet.encode().expect("encoding should succeed");
        let decoded = AdbPacket::decode(&encoded).expect("decoding should succeed");

        assert_eq!(decoded, packet);
    }

    #[test]
    fn rejects_invalid_magic() {
        let packet = AdbPacket::new(CNXN, 0, 0, Vec::new()).expect("packet should be valid");
        let mut encoded = packet.encode().expect("encoding should succeed");
        encoded[20] ^= 0x01;

        assert_eq!(AdbPacket::decode(&encoded), Err(PacketError::InvalidMagic));
    }

    #[test]
    fn rejects_payload_checksum_mismatch() {
        let packet = AdbPacket::new(WRTE, 1, 2, b"hello".to_vec()).expect("packet should be valid");
        let mut encoded = packet.encode().expect("encoding should succeed");
        *encoded.last_mut().expect("payload is non-empty") ^= 0x01;

        assert_eq!(
            AdbPacket::decode(&encoded),
            Err(PacketError::ChecksumMismatch)
        );
    }
}
