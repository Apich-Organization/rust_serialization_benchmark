#[cfg(feature = "buffa")]
#[path = "telemetry_buffa/mod.rs"]
pub mod telemetry_buffa_generated;
#[cfg(feature = "capnp")]
pub mod telemetry_capnp;
#[cfg(feature = "flatbuffers")]
#[path = "telemetry_generated.rs"]
#[allow(unused_imports, clippy::all)]
pub mod telemetry_fb;
#[cfg(feature = "prost")]
#[path = "prost.telemetry.rs"]
pub mod telemetry_prost;
#[cfg(feature = "protobuf")]
pub mod telemetry_protobuf;
#[cfg(feature = "protobuf4")]
use protobuf4_generated as proto4;

#[cfg(feature = "buffa")]
use telemetry_buffa_generated::prost::telemetry as telemetry_buffa;

#[cfg(feature = "flatbuffers")]
use flatbuffers::{FlatBufferBuilder, WIPOffset};
use rand::{Rng, RngExt};
#[cfg(feature = "capnp")]
pub use telemetry_capnp as cp;
#[cfg(feature = "flatbuffers")]
pub use telemetry_fb::telemetry as fb;

#[cfg(feature = "buffa")]
use crate::bench_buffa;
#[cfg(feature = "capnp")]
use crate::bench_capnp;
#[cfg(feature = "flatbuffers")]
use crate::bench_flatbuffers;
#[cfg(feature = "prost")]
use crate::bench_prost;
#[cfg(feature = "protobuf")]
use crate::bench_protobuf;
#[cfg(feature = "protobuf4")]
use crate::bench_protobuf4;
use crate::datasets::BorrowableData;
use crate::{generate_vec, Generate};

#[allow(ambiguous_associated_items)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Enumeration))]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode),
    bin_proto(discriminant_type = u8),
)]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::Decode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(
    feature = "borsh",
    derive(borsh::BorshSerialize, borsh::BorshDeserialize)
)]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(
    feature = "msgpacker",
    derive(msgpacker::MsgPacker, msgpacker::MsgUnpackerBorrowed)
)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(
    feature = "simd-json",
    derive(simd_json_derive::Serialize, simd_json_derive::Deserialize)
)]
#[cfg_attr(feature = "savefile", derive(savefile_derive::Savefile))]
#[cfg_attr(feature = "nanoserde", derive(nanoserde::SerBin, nanoserde::DeBin))]
#[cfg_attr(
    feature = "wincode",
    derive(wincode::SchemaWrite, wincode::SchemaRead),
    wincode(tag_encoding = "u8")
)]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
#[repr(u8)]
pub enum Severity {
    #[cfg_attr(feature = "bilrost", bilrost(0))]
    #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = 0))]
    #[cfg_attr(feature = "minicbor", n(0))]
    Trace,
    #[cfg_attr(feature = "bilrost", bilrost(1))]
    #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = 1))]
    #[cfg_attr(feature = "minicbor", n(1))]
    Debug,
    #[cfg_attr(feature = "bilrost", bilrost(2))]
    #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = 2))]
    #[cfg_attr(feature = "minicbor", n(2))]
    Info,
    #[cfg_attr(feature = "bilrost", bilrost(3))]
    #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = 3))]
    #[cfg_attr(feature = "minicbor", n(3))]
    Warn,
    #[cfg_attr(feature = "bilrost", bilrost(4))]
    #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = 4))]
    #[cfg_attr(feature = "minicbor", n(4))]
    Err,
    #[cfg_attr(feature = "bilrost", bilrost(5))]
    #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = 5))]
    #[cfg_attr(feature = "minicbor", n(5))]
    Fatal,
}

impl Generate for Severity {
    fn generate<R: Rng>(rng: &mut R) -> Self {
        match rng.random_range(0..6) {
            0 => Self::Trace,
            1 => Self::Debug,
            2 => Self::Info,
            3 => Self::Warn,
            4 => Self::Err,
            _ => Self::Fatal,
        }
    }
}

#[cfg(feature = "flatbuffers")]
impl From<Severity> for fb::Severity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Trace => fb::Severity::Trace,
            Severity::Debug => fb::Severity::Debug,
            Severity::Info => fb::Severity::Info,
            Severity::Warn => fb::Severity::Warn,
            Severity::Err => fb::Severity::Error,
            Severity::Fatal => fb::Severity::Fatal,
        }
    }
}

#[cfg(feature = "capnp")]
impl From<Severity> for cp::Severity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Trace => cp::Severity::Trace,
            Severity::Debug => cp::Severity::Debug,
            Severity::Info => cp::Severity::Info,
            Severity::Warn => cp::Severity::Warn,
            Severity::Err => cp::Severity::Error,
            Severity::Fatal => cp::Severity::Fatal,
        }
    }
}

#[cfg(feature = "prost")]
impl From<Severity> for telemetry_prost::Severity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Trace => Self::Trace,
            Severity::Debug => Self::Debug,
            Severity::Info => Self::Info,
            Severity::Warn => Self::Warn,
            Severity::Err => Self::Error,
            Severity::Fatal => Self::Fatal,
        }
    }
}

#[cfg(feature = "prost")]
impl From<telemetry_prost::Severity> for Severity {
    fn from(value: telemetry_prost::Severity) -> Self {
        match value {
            telemetry_prost::Severity::Trace => Self::Trace,
            telemetry_prost::Severity::Debug => Self::Debug,
            telemetry_prost::Severity::Info => Self::Info,
            telemetry_prost::Severity::Warn => Self::Warn,
            telemetry_prost::Severity::Error => Self::Err,
            telemetry_prost::Severity::Fatal => Self::Fatal,
        }
    }
}

#[cfg(feature = "buffa")]
impl From<Severity> for telemetry_buffa::Severity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Trace => Self::TRACE,
            Severity::Debug => Self::DEBUG,
            Severity::Info => Self::INFO,
            Severity::Warn => Self::WARN,
            Severity::Err => Self::ERROR,
            Severity::Fatal => Self::FATAL,
        }
    }
}

#[cfg(feature = "buffa")]
impl From<telemetry_buffa::Severity> for Severity {
    fn from(value: telemetry_buffa::Severity) -> Self {
        match value {
            telemetry_buffa::Severity::TRACE => Self::Trace,
            telemetry_buffa::Severity::DEBUG => Self::Debug,
            telemetry_buffa::Severity::INFO => Self::Info,
            telemetry_buffa::Severity::WARN => Self::Warn,
            telemetry_buffa::Severity::ERROR => Self::Err,
            telemetry_buffa::Severity::FATAL => Self::Fatal,
        }
    }
}

#[cfg(feature = "protobuf")]
impl From<Severity> for telemetry_protobuf::telemetry::Severity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Trace => Self::TRACE,
            Severity::Debug => Self::DEBUG,
            Severity::Info => Self::INFO,
            Severity::Warn => Self::WARN,
            Severity::Err => Self::ERROR,
            Severity::Fatal => Self::FATAL,
        }
    }
}

#[cfg(feature = "protobuf")]
impl From<telemetry_protobuf::telemetry::Severity> for Severity {
    fn from(value: telemetry_protobuf::telemetry::Severity) -> Self {
        match value {
            telemetry_protobuf::telemetry::Severity::TRACE => Self::Trace,
            telemetry_protobuf::telemetry::Severity::DEBUG => Self::Debug,
            telemetry_protobuf::telemetry::Severity::INFO => Self::Info,
            telemetry_protobuf::telemetry::Severity::WARN => Self::Warn,
            telemetry_protobuf::telemetry::Severity::ERROR => Self::Err,
            telemetry_protobuf::telemetry::Severity::FATAL => Self::Fatal,
        }
    }
}

#[cfg(feature = "protobuf4")]
impl From<Severity> for proto4::telemetry::Severity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Trace => Self::Trace,
            Severity::Debug => Self::Debug,
            Severity::Info => Self::Info,
            Severity::Warn => Self::Warn,
            Severity::Err => Self::Error,
            Severity::Fatal => Self::Fatal,
        }
    }
}

#[cfg(feature = "protobuf4")]
impl From<proto4::telemetry::Severity> for Severity {
    fn from(value: proto4::telemetry::Severity) -> Self {
        match value {
            proto4::telemetry::Severity::Trace => Self::Trace,
            proto4::telemetry::Severity::Debug => Self::Debug,
            proto4::telemetry::Severity::Info => Self::Info,
            proto4::telemetry::Severity::Warn => Self::Warn,
            proto4::telemetry::Severity::Error => Self::Err,
            proto4::telemetry::Severity::Fatal => Self::Fatal,
            _ => Self::Info,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode)
)]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::Decode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(
    feature = "borsh",
    derive(borsh::BorshSerialize, borsh::BorshDeserialize)
)]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPacker))]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(
    feature = "simd-json",
    derive(simd_json_derive::Serialize, simd_json_derive::Deserialize)
)]
#[cfg_attr(feature = "savefile", derive(savefile_derive::Savefile))]
#[cfg_attr(feature = "nanoserde", derive(nanoserde::SerBin, nanoserde::DeBin))]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct Tag {
    #[cfg_attr(feature = "minicbor", b(0))]
    pub key: String,
    #[cfg_attr(feature = "minicbor", b(1))]
    pub value: String,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::BorrowDecode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPackerBorrowed))]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct BorrowTag<'a> {
    #[cfg_attr(feature = "minicbor", b(0))]
    pub key: &'a str,
    #[cfg_attr(feature = "minicbor", b(1))]
    pub value: &'a str,
}

impl From<BorrowTag<'_>> for Tag {
    fn from(value: BorrowTag<'_>) -> Self {
        Self {
            key: value.key.to_owned(),
            value: value.value.to_owned(),
        }
    }
}

impl<'a> From<&'a Tag> for BorrowTag<'a> {
    fn from(value: &'a Tag) -> Self {
        Self {
            key: value.key.as_str(),
            value: value.value.as_str(),
        }
    }
}

impl Generate for Tag {
    fn generate<R: Rng>(rng: &mut R) -> Self {
        const KEYS: [&str; 6] = [
            "env",
            "region",
            "tenant.id",
            "路径/route",
            "quote\"key",
            "backslash\\k",
        ];
        const VALS: [&str; 6] = [
            "prod-ap-east-1",
            "us-west-2",
            "用户-42-🚀",
            "line1\nline2\ttab",
            "{\"ok\":true}",
            "C:\\var\\log\\trace",
        ];
        Self {
            key: KEYS[rng.random_range(0..KEYS.len())].to_owned(),
            value: VALS[rng.random_range(0..VALS.len())].to_owned(),
        }
    }
}

#[cfg(feature = "flatbuffers")]
impl<'a> bench_flatbuffers::Serialize<'a> for Tag {
    type Target = fb::Tag<'a>;

    #[inline]
    fn serialize_fb<'b>(&self, fbb: &'b mut FlatBufferBuilder<'a>) -> WIPOffset<Self::Target>
    where
        'a: 'b,
    {
        let key = fbb.create_string(&self.key);
        let value = fbb.create_string(&self.value);
        let mut b = fb::TagBuilder::new(fbb);
        b.add_key(key);
        b.add_value(value);
        b.finish()
    }
}

#[cfg(feature = "capnp")]
impl<'a> bench_capnp::Serialize<'a> for Tag {
    type Reader = cp::tag::Reader<'a>;
    type Builder = cp::tag::Builder<'a>;

    #[inline]
    fn serialize_capnp(&self, builder: &mut Self::Builder) {
        use capnp::text::Reader;
        builder.set_key(Reader(self.key.as_bytes()));
        builder.set_value(Reader(self.value.as_bytes()));
    }
}

#[cfg(feature = "prost")]
impl bench_prost::Serialize for Tag {
    type Message = telemetry_prost::Tag;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            key: self.key.clone(),
            value: self.value.clone(),
        }
    }
}

#[cfg(feature = "prost")]
impl From<telemetry_prost::Tag> for Tag {
    fn from(value: telemetry_prost::Tag) -> Self {
        Self {
            key: value.key,
            value: value.value,
        }
    }
}

#[cfg(feature = "buffa")]
impl bench_buffa::Serialize for Tag {
    type Message = telemetry_buffa::Tag;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            key: self.key.clone(),
            value: self.value.clone(),
            ..Default::default()
        }
    }
}

#[cfg(feature = "buffa")]
impl From<telemetry_buffa::Tag> for Tag {
    fn from(value: telemetry_buffa::Tag) -> Self {
        Self {
            key: value.key,
            value: value.value,
        }
    }
}

#[cfg(feature = "protobuf")]
impl bench_protobuf::Serialize for Tag {
    type Message = telemetry_protobuf::telemetry::Tag;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            key: self.key.clone(),
            value: self.value.clone(),
            special_fields: protobuf::SpecialFields::new(),
        }
    }
}

#[cfg(feature = "protobuf")]
impl From<telemetry_protobuf::telemetry::Tag> for Tag {
    fn from(value: telemetry_protobuf::telemetry::Tag) -> Self {
        Self {
            key: value.key,
            value: value.value,
        }
    }
}

#[cfg(feature = "protobuf4")]
impl bench_protobuf4::Serialize for Tag {
    type Message = proto4::telemetry::Tag;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        protobuf4::proto!(Self::Message {
            key: &self.key,
            value: &self.value,
        })
    }

    fn from_view(value: proto4::telemetry::TagView) -> Self {
        Self {
            key: value.key().to_string(),
            value: value.value().to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode)
)]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::Decode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(
    feature = "borsh",
    derive(borsh::BorshSerialize, borsh::BorshDeserialize)
)]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPacker))]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(
    feature = "simd-json",
    derive(simd_json_derive::Serialize, simd_json_derive::Deserialize)
)]
#[cfg_attr(feature = "savefile", derive(savefile_derive::Savefile))]
#[cfg_attr(feature = "nanoserde", derive(nanoserde::SerBin, nanoserde::DeBin))]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct SpanEvent {
    #[cfg_attr(feature = "minicbor", n(0))]
    pub offset_ns: i64,
    #[cfg_attr(feature = "minicbor", b(1))]
    pub name: String,
    #[cfg_attr(feature = "minicbor", n(2))]
    pub dropped: bool,
    #[cfg_attr(feature = "minicbor", n(3))]
    pub measurement: Option<f64>,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::BorrowDecode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPackerBorrowed))]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct BorrowSpanEvent<'a> {
    #[cfg_attr(feature = "minicbor", n(0))]
    pub offset_ns: i64,
    #[cfg_attr(feature = "minicbor", b(1))]
    pub name: &'a str,
    #[cfg_attr(feature = "minicbor", n(2))]
    pub dropped: bool,
    #[cfg_attr(feature = "minicbor", n(3))]
    pub measurement: Option<f64>,
}

impl From<BorrowSpanEvent<'_>> for SpanEvent {
    fn from(value: BorrowSpanEvent<'_>) -> Self {
        Self {
            offset_ns: value.offset_ns,
            name: value.name.to_owned(),
            dropped: value.dropped,
            measurement: value.measurement,
        }
    }
}

impl<'a> From<&'a SpanEvent> for BorrowSpanEvent<'a> {
    fn from(value: &'a SpanEvent) -> Self {
        Self {
            offset_ns: value.offset_ns,
            name: value.name.as_str(),
            dropped: value.dropped,
            measurement: value.measurement,
        }
    }
}

impl Generate for SpanEvent {
    fn generate<R: Rng>(rng: &mut R) -> Self {
        const NAMES: [&str; 4] = [
            "db.query",
            "缓存命中",
            "tls.handshake\\v1.3",
            "render\"frame\"",
        ];
        let measurement = if rng.random_bool(0.5) {
            Some(if rng.random_bool(0.1) {
                -0.0
            } else {
                rng.random_range(-1e6_f64..1e6_f64)
            })
        } else {
            None
        };
        Self {
            offset_ns: rng.random_range(-10_000_000..10_000_000),
            name: NAMES[rng.random_range(0..NAMES.len())].to_owned(),
            dropped: rng.random_bool(0.25),
            measurement,
        }
    }
}

#[cfg(feature = "flatbuffers")]
impl<'a> bench_flatbuffers::Serialize<'a> for SpanEvent {
    type Target = fb::SpanEvent<'a>;

    #[inline]
    fn serialize_fb<'b>(&self, fbb: &'b mut FlatBufferBuilder<'a>) -> WIPOffset<Self::Target>
    where
        'a: 'b,
    {
        let name = fbb.create_string(&self.name);
        let mut b = fb::SpanEventBuilder::new(fbb);
        b.add_offset_ns(self.offset_ns);
        b.add_name(name);
        b.add_dropped(self.dropped);
        if let Some(m) = self.measurement {
            b.add_measurement(m);
        }
        b.finish()
    }
}

#[cfg(feature = "capnp")]
impl<'a> bench_capnp::Serialize<'a> for SpanEvent {
    type Reader = cp::span_event::Reader<'a>;
    type Builder = cp::span_event::Builder<'a>;

    #[inline]
    fn serialize_capnp(&self, builder: &mut Self::Builder) {
        use capnp::text::Reader;
        builder.set_offset_ns(self.offset_ns);
        builder.set_name(Reader(self.name.as_bytes()));
        builder.set_dropped(self.dropped);
        if let Some(m) = self.measurement {
            builder.set_has_measurement(true);
            builder.set_measurement(m);
        } else {
            builder.set_has_measurement(false);
        }
    }
}

#[cfg(feature = "prost")]
impl bench_prost::Serialize for SpanEvent {
    type Message = telemetry_prost::SpanEvent;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            offset_ns: self.offset_ns,
            name: self.name.clone(),
            dropped: self.dropped,
            measurement: self.measurement,
        }
    }
}

#[cfg(feature = "prost")]
impl From<telemetry_prost::SpanEvent> for SpanEvent {
    fn from(value: telemetry_prost::SpanEvent) -> Self {
        Self {
            offset_ns: value.offset_ns,
            name: value.name,
            dropped: value.dropped,
            measurement: value.measurement,
        }
    }
}

#[cfg(feature = "buffa")]
impl bench_buffa::Serialize for SpanEvent {
    type Message = telemetry_buffa::SpanEvent;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            offset_ns: self.offset_ns,
            name: self.name.clone(),
            dropped: self.dropped,
            measurement: self.measurement,
            ..Default::default()
        }
    }
}

#[cfg(feature = "buffa")]
impl From<telemetry_buffa::SpanEvent> for SpanEvent {
    fn from(value: telemetry_buffa::SpanEvent) -> Self {
        Self {
            offset_ns: value.offset_ns,
            name: value.name,
            dropped: value.dropped,
            measurement: value.measurement,
        }
    }
}

#[cfg(feature = "protobuf")]
impl bench_protobuf::Serialize for SpanEvent {
    type Message = telemetry_protobuf::telemetry::SpanEvent;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            offset_ns: self.offset_ns,
            name: self.name.clone(),
            dropped: self.dropped,
            measurement: self.measurement,
            special_fields: protobuf::SpecialFields::new(),
        }
    }
}

#[cfg(feature = "protobuf")]
impl From<telemetry_protobuf::telemetry::SpanEvent> for SpanEvent {
    fn from(value: telemetry_protobuf::telemetry::SpanEvent) -> Self {
        Self {
            offset_ns: value.offset_ns,
            name: value.name,
            dropped: value.dropped,
            measurement: value.measurement,
        }
    }
}

#[cfg(feature = "protobuf4")]
impl bench_protobuf4::Serialize for SpanEvent {
    type Message = proto4::telemetry::SpanEvent;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        let mut msg = protobuf4::proto!(Self::Message {
            offset_ns: self.offset_ns,
            name: &self.name,
            dropped: self.dropped,
        });
        if let Some(m) = self.measurement {
            msg.set_measurement(m);
        }
        msg
    }

    fn from_view(value: proto4::telemetry::SpanEventView) -> Self {
        Self {
            offset_ns: value.offset_ns(),
            name: value.name().to_string(),
            dropped: value.dropped(),
            measurement: value.has_measurement().then(|| value.measurement()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode)
)]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::Decode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(
    feature = "borsh",
    derive(borsh::BorshSerialize, borsh::BorshDeserialize)
)]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPacker))]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(
    feature = "simd-json",
    derive(simd_json_derive::Serialize, simd_json_derive::Deserialize)
)]
#[cfg_attr(feature = "savefile", derive(savefile_derive::Savefile))]
#[cfg_attr(feature = "nanoserde", derive(nanoserde::SerBin, nanoserde::DeBin))]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct TelemetryRecord {
    #[cfg_attr(feature = "minicbor", n(0))]
    pub trace_id: u64,
    #[cfg_attr(feature = "minicbor", n(1))]
    pub timestamp_ns: i64,
    #[cfg_attr(feature = "minicbor", n(2))]
    pub delta_ns: i64,
    #[cfg_attr(feature = "minicbor", n(3))]
    pub sequence: u32,
    #[cfg_attr(feature = "minicbor", n(4))]
    pub status_code: i32,
    #[cfg_attr(feature = "minicbor", n(5))]
    pub severity: Severity,
    #[cfg_attr(feature = "minicbor", n(6))]
    pub sampled: bool,
    #[cfg_attr(feature = "minicbor", n(7))]
    pub cpu_usage: f64,
    #[cfg_attr(feature = "minicbor", n(8))]
    pub latency_ms: f32,
    #[cfg_attr(feature = "minicbor", b(9))]
    pub service: String,
    #[cfg_attr(feature = "minicbor", b(10))]
    pub message: String,
    #[cfg_attr(feature = "minicbor", b(11))]
    pub error_detail: Option<String>,
    #[cfg_attr(feature = "minicbor", n(12))]
    pub retry_after_ms: Option<i64>,
    #[cfg_attr(feature = "bilrost", bilrost(encoding(plainbytes)))]
    #[cfg_attr(feature = "minicbor", b(13))]
    pub payload: Vec<u8>,
    #[cfg_attr(feature = "bilrost", bilrost(encoding(packed)))]
    #[cfg_attr(feature = "minicbor", b(14))]
    pub tags: Vec<Tag>,
    #[cfg_attr(feature = "bilrost", bilrost(encoding(packed)))]
    #[cfg_attr(feature = "minicbor", b(15))]
    pub events: Vec<SpanEvent>,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::BorrowDecode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPackerBorrowed))]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct BorrowTelemetryRecord<'a> {
    #[cfg_attr(feature = "minicbor", n(0))]
    pub trace_id: u64,
    #[cfg_attr(feature = "minicbor", n(1))]
    pub timestamp_ns: i64,
    #[cfg_attr(feature = "minicbor", n(2))]
    pub delta_ns: i64,
    #[cfg_attr(feature = "minicbor", n(3))]
    pub sequence: u32,
    #[cfg_attr(feature = "minicbor", n(4))]
    pub status_code: i32,
    #[cfg_attr(feature = "minicbor", n(5))]
    pub severity: Severity,
    #[cfg_attr(feature = "minicbor", n(6))]
    pub sampled: bool,
    #[cfg_attr(feature = "minicbor", n(7))]
    pub cpu_usage: f64,
    #[cfg_attr(feature = "minicbor", n(8))]
    pub latency_ms: f32,
    #[cfg_attr(feature = "minicbor", b(9))]
    pub service: &'a str,
    #[cfg_attr(feature = "minicbor", b(10))]
    pub message: &'a str,
    #[cfg_attr(feature = "minicbor", b(11))]
    pub error_detail: Option<&'a str>,
    #[cfg_attr(feature = "minicbor", n(12))]
    pub retry_after_ms: Option<i64>,
    #[cfg_attr(feature = "bilrost", bilrost(encoding(plainbytes)))]
    #[cfg_attr(feature = "minicbor", b(13))]
    pub payload: Vec<u8>,
    #[cfg_attr(feature = "bilrost", bilrost(encoding(packed)))]
    #[cfg_attr(feature = "minicbor", b(14))]
    #[serde(borrow)]
    pub tags: Vec<BorrowTag<'a>>,
    #[cfg_attr(feature = "bilrost", bilrost(encoding(packed)))]
    #[cfg_attr(feature = "minicbor", b(15))]
    #[serde(borrow)]
    pub events: Vec<BorrowSpanEvent<'a>>,
}

impl From<BorrowTelemetryRecord<'_>> for TelemetryRecord {
    fn from(value: BorrowTelemetryRecord<'_>) -> Self {
        Self {
            trace_id: value.trace_id,
            timestamp_ns: value.timestamp_ns,
            delta_ns: value.delta_ns,
            sequence: value.sequence,
            status_code: value.status_code,
            severity: value.severity,
            sampled: value.sampled,
            cpu_usage: value.cpu_usage,
            latency_ms: value.latency_ms,
            service: value.service.to_owned(),
            message: value.message.to_owned(),
            error_detail: value.error_detail.map(str::to_owned),
            retry_after_ms: value.retry_after_ms,
            payload: value.payload,
            tags: value.tags.into_iter().map(Into::into).collect(),
            events: value.events.into_iter().map(Into::into).collect(),
        }
    }
}

impl<'a> From<&'a TelemetryRecord> for BorrowTelemetryRecord<'a> {
    fn from(value: &'a TelemetryRecord) -> Self {
        Self {
            trace_id: value.trace_id,
            timestamp_ns: value.timestamp_ns,
            delta_ns: value.delta_ns,
            sequence: value.sequence,
            status_code: value.status_code,
            severity: value.severity,
            sampled: value.sampled,
            cpu_usage: value.cpu_usage,
            latency_ms: value.latency_ms,
            service: value.service.as_str(),
            message: value.message.as_str(),
            error_detail: value.error_detail.as_deref(),
            retry_after_ms: value.retry_after_ms,
            payload: value.payload.clone(),
            tags: value.tags.iter().map(Into::into).collect(),
            events: value.events.iter().map(Into::into).collect(),
        }
    }
}

impl Generate for TelemetryRecord {
    fn generate<R: Rng>(rng: &mut R) -> Self {
        const SERVICES: [&str; 4] = [
            "ingest-gateway",
            "遥测核心-v2",
            "auth/\"proxy\"",
            "edge\\collector",
        ];
        const MESSAGES: [&str; 5] = [
            "请求处理完成：耗时 12.3ms，状态正常 ✅",
            "Escape test: \"quoted\", \\backslash\\, newline\n\tand tab",
            "High-cardinality span flushed across 4 shards 🚀🔥",
            "Timeout waiting for upstream replica #3 after 2500ms",
            "Unicode mix: αβγδ ∑∫√∞ 日本語 한국어 العربية",
        ];
        const ERRORS: [&str; 3] = [
            "E_CONN_RESET: peer closed \"stream\" abruptly\nretry=true",
            "校验失败：签名不匹配 (expected 0xdeadbeef)",
            "deadline exceeded at stage \\compute\\kernel",
        ];

        // Force high-bit u64 (>= 1 << 56) and negative i64 to defeat naive varint assumptions.
        let trace_id = rng.random::<u64>() | (1u64 << 60);
        let timestamp_ns = if rng.random_bool(0.5) {
            rng.random_range(i64::MIN / 2..-1)
        } else {
            rng.random_range(1_700_000_000_000_000_000..i64::MAX / 2)
        };
        let delta_ns = rng.random_range(-1_000_000_000..1_000_000_000);

        let payload_len = rng.random_range(16..=96);
        let mut payload = Vec::with_capacity(payload_len);
        for _ in 0..payload_len {
            payload.push(rng.random());
        }

        Self {
            trace_id,
            timestamp_ns,
            delta_ns,
            sequence: rng.random(),
            status_code: rng.random_range(-500..=599),
            severity: Severity::generate(rng),
            sampled: rng.random_bool(0.5),
            cpu_usage: rng.random_range(0.0..100.0),
            latency_ms: rng.random_range(0.001..5000.0),
            service: SERVICES[rng.random_range(0..SERVICES.len())].to_owned(),
            message: MESSAGES[rng.random_range(0..MESSAGES.len())].to_owned(),
            error_detail: rng
                .random_bool(0.4)
                .then(|| ERRORS[rng.random_range(0..ERRORS.len())].to_owned()),
            retry_after_ms: rng.random_bool(0.5).then(|| rng.random_range(-100..60_000)),
            payload,
            tags: generate_vec(rng, 1..5),
            events: generate_vec(rng, 0..4),
        }
    }
}

#[cfg(feature = "flatbuffers")]
impl<'a> bench_flatbuffers::Serialize<'a> for TelemetryRecord {
    type Target = fb::TelemetryRecord<'a>;

    #[inline]
    fn serialize_fb<'b>(&self, fbb: &'b mut FlatBufferBuilder<'a>) -> WIPOffset<Self::Target>
    where
        'a: 'b,
    {
        let service = fbb.create_string(&self.service);
        let message = fbb.create_string(&self.message);
        let error_detail = self.error_detail.as_deref().map(|s| fbb.create_string(s));
        let payload = fbb.create_vector(&self.payload);

        let tag_offsets: Vec<_> = self.tags.iter().map(|t| t.serialize_fb(fbb)).collect();
        let tags = fbb.create_vector(&tag_offsets);

        let event_offsets: Vec<_> = self.events.iter().map(|e| e.serialize_fb(fbb)).collect();
        let events = fbb.create_vector(&event_offsets);

        let mut b = fb::TelemetryRecordBuilder::new(fbb);
        b.add_trace_id(self.trace_id);
        b.add_timestamp_ns(self.timestamp_ns);
        b.add_delta_ns(self.delta_ns);
        b.add_sequence(self.sequence);
        b.add_status_code(self.status_code);
        b.add_severity(self.severity.into());
        b.add_sampled(self.sampled);
        b.add_cpu_usage(self.cpu_usage);
        b.add_latency_ms(self.latency_ms);
        b.add_service(service);
        b.add_message(message);
        if let Some(ed) = error_detail {
            b.add_error_detail(ed);
        }
        if let Some(r) = self.retry_after_ms {
            b.add_retry_after_ms(r);
        }
        b.add_payload(payload);
        b.add_tags(tags);
        b.add_events(events);
        b.finish()
    }
}

#[cfg(feature = "capnp")]
impl<'a> bench_capnp::Serialize<'a> for TelemetryRecord {
    type Reader = cp::telemetry_record::Reader<'a>;
    type Builder = cp::telemetry_record::Builder<'a>;

    #[inline]
    fn serialize_capnp(&self, builder: &mut Self::Builder) {
        use capnp::text::Reader;

        builder.set_trace_id(self.trace_id);
        builder.set_timestamp_ns(self.timestamp_ns);
        builder.set_delta_ns(self.delta_ns);
        builder.set_sequence(self.sequence);
        builder.set_status_code(self.status_code);
        builder.set_severity(self.severity.into());
        builder.set_sampled(self.sampled);
        builder.set_cpu_usage(self.cpu_usage);
        builder.set_latency_ms(self.latency_ms);
        builder.set_service(Reader(self.service.as_bytes()));
        builder.set_message(Reader(self.message.as_bytes()));
        if let Some(ed) = &self.error_detail {
            builder.set_has_error_detail(true);
            builder.set_error_detail(Reader(ed.as_bytes()));
        } else {
            builder.set_has_error_detail(false);
        }
        if let Some(r) = self.retry_after_ms {
            builder.set_has_retry_after_ms(true);
            builder.set_retry_after_ms(r);
        } else {
            builder.set_has_retry_after_ms(false);
        }
        builder.set_payload(&self.payload);

        let mut tags = builder.reborrow().init_tags(self.tags.len() as u32);
        for (i, t) in self.tags.iter().enumerate() {
            t.serialize_capnp(&mut tags.reborrow().get(i as u32));
        }
        let mut events = builder.reborrow().init_events(self.events.len() as u32);
        for (i, e) in self.events.iter().enumerate() {
            e.serialize_capnp(&mut events.reborrow().get(i as u32));
        }
    }
}

#[cfg(feature = "prost")]
impl bench_prost::Serialize for TelemetryRecord {
    type Message = telemetry_prost::TelemetryRecord;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            trace_id: self.trace_id,
            timestamp_ns: self.timestamp_ns,
            delta_ns: self.delta_ns,
            sequence: self.sequence,
            status_code: self.status_code,
            severity: telemetry_prost::Severity::from(self.severity).into(),
            sampled: self.sampled,
            cpu_usage: self.cpu_usage,
            latency_ms: self.latency_ms,
            service: self.service.clone(),
            message: self.message.clone(),
            error_detail: self.error_detail.clone(),
            retry_after_ms: self.retry_after_ms,
            payload: self.payload.clone(),
            tags: self.tags.iter().map(|t| t.serialize_pb()).collect(),
            events: self.events.iter().map(|e| e.serialize_pb()).collect(),
        }
    }
}

#[cfg(feature = "prost")]
impl From<telemetry_prost::TelemetryRecord> for TelemetryRecord {
    fn from(value: telemetry_prost::TelemetryRecord) -> Self {
        let sev = telemetry_prost::Severity::try_from(value.severity).unwrap();
        Self {
            trace_id: value.trace_id,
            timestamp_ns: value.timestamp_ns,
            delta_ns: value.delta_ns,
            sequence: value.sequence,
            status_code: value.status_code,
            severity: sev.into(),
            sampled: value.sampled,
            cpu_usage: value.cpu_usage,
            latency_ms: value.latency_ms,
            service: value.service,
            message: value.message,
            error_detail: value.error_detail,
            retry_after_ms: value.retry_after_ms,
            payload: value.payload,
            tags: value.tags.into_iter().map(Into::into).collect(),
            events: value.events.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(feature = "buffa")]
impl bench_buffa::Serialize for TelemetryRecord {
    type Message = telemetry_buffa::TelemetryRecord;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            trace_id: self.trace_id,
            timestamp_ns: self.timestamp_ns,
            delta_ns: self.delta_ns,
            sequence: self.sequence,
            status_code: self.status_code,
            severity: telemetry_buffa::Severity::from(self.severity).into(),
            sampled: self.sampled,
            cpu_usage: self.cpu_usage,
            latency_ms: self.latency_ms,
            service: self.service.clone(),
            message: self.message.clone(),
            error_detail: self.error_detail.clone(),
            retry_after_ms: self.retry_after_ms,
            payload: self.payload.clone(),
            tags: self.tags.iter().map(|t| t.serialize_pb()).collect(),
            events: self.events.iter().map(|e| e.serialize_pb()).collect(),
            ..Default::default()
        }
    }
}

#[cfg(feature = "buffa")]
impl From<telemetry_buffa::TelemetryRecord> for TelemetryRecord {
    fn from(value: telemetry_buffa::TelemetryRecord) -> Self {
        Self {
            trace_id: value.trace_id,
            timestamp_ns: value.timestamp_ns,
            delta_ns: value.delta_ns,
            sequence: value.sequence,
            status_code: value.status_code,
            severity: match value.severity {
                ::buffa::EnumValue::Known(s) => s.into(),
                _ => Severity::Info,
            },
            sampled: value.sampled,
            cpu_usage: value.cpu_usage,
            latency_ms: value.latency_ms,
            service: value.service,
            message: value.message,
            error_detail: value.error_detail,
            retry_after_ms: value.retry_after_ms,
            payload: value.payload,
            tags: value.tags.into_iter().map(Into::into).collect(),
            events: value.events.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(feature = "protobuf")]
impl bench_protobuf::Serialize for TelemetryRecord {
    type Message = telemetry_protobuf::telemetry::TelemetryRecord;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            trace_id: self.trace_id,
            timestamp_ns: self.timestamp_ns,
            delta_ns: self.delta_ns,
            sequence: self.sequence,
            status_code: self.status_code,
            severity: telemetry_protobuf::telemetry::Severity::from(self.severity).into(),
            sampled: self.sampled,
            cpu_usage: self.cpu_usage,
            latency_ms: self.latency_ms,
            service: self.service.clone(),
            message: self.message.clone(),
            error_detail: self.error_detail.clone(),
            retry_after_ms: self.retry_after_ms,
            payload: self.payload.clone(),
            tags: self.tags.iter().map(|t| t.serialize_pb()).collect(),
            events: self.events.iter().map(|e| e.serialize_pb()).collect(),
            special_fields: protobuf::SpecialFields::new(),
        }
    }
}

#[cfg(feature = "protobuf")]
impl From<telemetry_protobuf::telemetry::TelemetryRecord> for TelemetryRecord {
    fn from(value: telemetry_protobuf::telemetry::TelemetryRecord) -> Self {
        Self {
            trace_id: value.trace_id,
            timestamp_ns: value.timestamp_ns,
            delta_ns: value.delta_ns,
            sequence: value.sequence,
            status_code: value.status_code,
            severity: value.severity.unwrap().into(),
            sampled: value.sampled,
            cpu_usage: value.cpu_usage,
            latency_ms: value.latency_ms,
            service: value.service,
            message: value.message,
            error_detail: value.error_detail,
            retry_after_ms: value.retry_after_ms,
            payload: value.payload,
            tags: value.tags.into_iter().map(Into::into).collect(),
            events: value.events.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(feature = "protobuf4")]
impl bench_protobuf4::Serialize for TelemetryRecord {
    type Message = proto4::telemetry::TelemetryRecord;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        let mut msg = protobuf4::proto!(Self::Message {
            trace_id: self.trace_id,
            timestamp_ns: self.timestamp_ns,
            delta_ns: self.delta_ns,
            sequence: self.sequence,
            status_code: self.status_code,
            severity: proto4::telemetry::Severity::from(self.severity),
            sampled: self.sampled,
            cpu_usage: self.cpu_usage,
            latency_ms: self.latency_ms,
            service: &self.service,
            message: &self.message,
            payload: self.payload.as_slice(),
        });
        if let Some(ed) = &self.error_detail {
            msg.set_error_detail(ed);
        }
        if let Some(r) = self.retry_after_ms {
            msg.set_retry_after_ms(r);
        }
        msg.tags_mut()
            .extend(self.tags.iter().map(|t| t.serialize_pb()));
        msg.events_mut()
            .extend(self.events.iter().map(|e| e.serialize_pb()));
        msg
    }

    fn from_view(value: proto4::telemetry::TelemetryRecordView) -> Self {
        Self {
            trace_id: value.trace_id(),
            timestamp_ns: value.timestamp_ns(),
            delta_ns: value.delta_ns(),
            sequence: value.sequence(),
            status_code: value.status_code(),
            severity: value.severity().into(),
            sampled: value.sampled(),
            cpu_usage: value.cpu_usage(),
            latency_ms: value.latency_ms(),
            service: value.service().to_string(),
            message: value.message().to_string(),
            error_detail: value.error_detail_opt().map(|s| s.to_string()),
            retry_after_ms: value.retry_after_ms_opt(),
            payload: value.payload().to_vec(),
            tags: value.tags().iter().map(Tag::from_view).collect(),
            events: value.events().iter().map(SpanEvent::from_view).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode)
)]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::Decode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(
    feature = "borsh",
    derive(borsh::BorshSerialize, borsh::BorshDeserialize)
)]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPacker))]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(
    feature = "simd-json",
    derive(simd_json_derive::Serialize, simd_json_derive::Deserialize)
)]
#[cfg_attr(feature = "savefile", derive(savefile_derive::Savefile))]
#[cfg_attr(feature = "nanoserde", derive(nanoserde::SerBin, nanoserde::DeBin))]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct TelemetryBatch {
    #[cfg_attr(feature = "bilrost", bilrost(encoding(packed)))]
    #[cfg_attr(feature = "minicbor", n(0))]
    pub records: Vec<TelemetryRecord>,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "bilrost", derive(bilrost::Message))]
#[cfg_attr(
    feature = "bincode-next",
    derive(bincode_next::Encode, bincode_next::BorrowDecode)
)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "minicbor", derive(minicbor::Encode, minicbor::Decode))]
#[cfg_attr(feature = "msgpacker", derive(msgpacker::MsgPackerBorrowed))]
#[derive(serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "wincode", derive(wincode::SchemaWrite, wincode::SchemaRead))]
#[cfg_attr(
    feature = "zerompk",
    derive(zerompk::ToMessagePack, zerompk::FromMessagePack)
)]
pub struct BorrowTelemetryBatch<'a> {
    #[cfg_attr(feature = "bilrost", bilrost(encoding(packed)))]
    #[cfg_attr(feature = "minicbor", b(0))]
    #[serde(borrow)]
    pub records: Vec<BorrowTelemetryRecord<'a>>,
}

impl From<BorrowTelemetryBatch<'_>> for TelemetryBatch {
    fn from(value: BorrowTelemetryBatch<'_>) -> Self {
        Self {
            records: value.records.into_iter().map(Into::into).collect(),
        }
    }
}

impl<'a> From<&'a TelemetryBatch> for BorrowTelemetryBatch<'a> {
    fn from(value: &'a TelemetryBatch) -> Self {
        Self {
            records: value.records.iter().map(Into::into).collect(),
        }
    }
}

impl BorrowableData for TelemetryBatch {
    type Borrowed<'a> = BorrowTelemetryBatch<'a>;
}

#[cfg(feature = "flatbuffers")]
impl<'a> bench_flatbuffers::Serialize<'a> for TelemetryBatch {
    type Target = fb::TelemetryBatch<'a>;

    #[inline]
    fn serialize_fb<'b>(&self, fbb: &'b mut FlatBufferBuilder<'a>) -> WIPOffset<Self::Target>
    where
        'a: 'b,
    {
        let mut records = Vec::with_capacity(self.records.len());
        for rec in &self.records {
            records.push(rec.serialize_fb(fbb));
        }
        let records = fbb.create_vector(&records);
        let mut b = fb::TelemetryBatchBuilder::new(fbb);
        b.add_records(records);
        b.finish()
    }
}

#[cfg(feature = "capnp")]
impl<'a> bench_capnp::Serialize<'a> for TelemetryBatch {
    type Reader = cp::telemetry_batch::Reader<'a>;
    type Builder = cp::telemetry_batch::Builder<'a>;

    #[inline]
    fn serialize_capnp(&self, builder: &mut Self::Builder) {
        let mut records = builder.reborrow().init_records(self.records.len() as u32);
        for (i, value) in self.records.iter().enumerate() {
            value.serialize_capnp(&mut records.reborrow().get(i as u32));
        }
    }
}

#[cfg(feature = "prost")]
impl bench_prost::Serialize for TelemetryBatch {
    type Message = telemetry_prost::TelemetryBatch;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            records: self.records.iter().map(|r| r.serialize_pb()).collect(),
        }
    }
}

#[cfg(feature = "prost")]
impl From<telemetry_prost::TelemetryBatch> for TelemetryBatch {
    fn from(value: telemetry_prost::TelemetryBatch) -> Self {
        Self {
            records: value.records.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(feature = "buffa")]
impl bench_buffa::Serialize for TelemetryBatch {
    type Message = telemetry_buffa::TelemetryBatch;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        Self::Message {
            records: self.records.iter().map(|r| r.serialize_pb()).collect(),
            ..Default::default()
        }
    }
}

#[cfg(feature = "buffa")]
impl From<telemetry_buffa::TelemetryBatch> for TelemetryBatch {
    fn from(value: telemetry_buffa::TelemetryBatch) -> Self {
        Self {
            records: value.records.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(feature = "protobuf")]
impl bench_protobuf::Serialize for TelemetryBatch {
    type Message = telemetry_protobuf::telemetry::TelemetryBatch;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        let mut result = Self::Message::new();
        for rec in &self.records {
            result.records.push(rec.serialize_pb());
        }
        result
    }
}

#[cfg(feature = "protobuf")]
impl From<telemetry_protobuf::telemetry::TelemetryBatch> for TelemetryBatch {
    fn from(value: telemetry_protobuf::telemetry::TelemetryBatch) -> Self {
        Self {
            records: value.records.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(feature = "protobuf4")]
impl bench_protobuf4::Serialize for TelemetryBatch {
    type Message = proto4::telemetry::TelemetryBatch;

    #[inline]
    fn serialize_pb(&self) -> Self::Message {
        let mut result = Self::Message::new();
        result
            .records_mut()
            .extend(self.records.iter().map(|r| r.serialize_pb()));
        result
    }

    fn from_view(value: proto4::telemetry::TelemetryBatchView) -> Self {
        Self {
            records: value
                .records()
                .iter()
                .map(TelemetryRecord::from_view)
                .collect(),
        }
    }
}
