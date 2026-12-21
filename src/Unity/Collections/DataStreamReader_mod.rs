use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+DataStreamReader")]
cordl_type! {
    #[il2cpp("Unity.Collections", "DataStreamReader", feature = "Unity+Collections+DataStreamReader")]
    struct DataStreamReader {
        fields {
            pub m_BufferPtr: __il::Gc<__il::Il2CppObject>,
            pub m_Context: crate::Unity::Collections::DataStreamReader_Context,
            pub m_Length: i32,
        }
        types {
            #[cfg(feature = "Unity+Collections+DataStreamReader+Context")]
            pub Context = crate::Unity::Collections::DataStreamReader_Context;
        }
        methods {
            static fn ByteSwap_i16_0(val: i16) -> i16 = "ByteSwap";
            static fn ByteSwap_i32_1(val: i32) -> i32 = "ByteSwap";
            static fn CheckBits(numBits: i32);
            inst fn CheckRead();
            inst fn FillBitBuffer();
            inst fn Flush();
            inst fn GetBitsRead() -> i32;
            inst fn GetBytesRead() -> i32;
            static fn Initialize(_cordl_self: __il::ByRefMut<crate::Unity::Collections::DataStreamReader>, array: crate::Unity::Collections::NativeArray_1<u8>);
            inst fn ReadByte() -> u8;
            inst fn ReadBytesInternal(data: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn ReadBytes_NativeArray_1_0(array: crate::Unity::Collections::NativeArray_1<u8>) = "ReadBytes";
            inst fn ReadBytes_Span_1_1(span: crate::System::Span_1<u8>) = "ReadBytes";
            inst fn ReadDouble() -> f64;
            inst fn ReadFixedString(array: crate::Unity::Collections::NativeArray_1<u8>) -> u16;
            inst fn ReadFixedString128() -> crate::Unity::Collections::FixedString128Bytes;
            inst fn ReadFixedString32() -> crate::Unity::Collections::FixedString32Bytes;
            inst fn ReadFixedString4096() -> crate::Unity::Collections::FixedString4096Bytes;
            inst fn ReadFixedString512() -> crate::Unity::Collections::FixedString512Bytes;
            inst fn ReadFixedString64() -> crate::Unity::Collections::FixedString64Bytes;
            inst fn ReadFixedStringInternal(data: __il::Gc<__il::Il2CppObject>, maxLength: i32) -> u16;
            inst fn ReadFloat() -> f32;
            inst fn ReadInt() -> i32;
            inst fn ReadIntNetworkByteOrder() -> i32;
            inst fn ReadLong() -> i64;
            inst fn ReadPackedDouble(model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> f64;
            inst fn ReadPackedDoubleDelta(baseline: f64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> f64;
            inst fn ReadPackedFixedString128Delta(baseline: crate::Unity::Collections::FixedString128Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> crate::Unity::Collections::FixedString128Bytes;
            inst fn ReadPackedFixedString32Delta(baseline: crate::Unity::Collections::FixedString32Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> crate::Unity::Collections::FixedString32Bytes;
            inst fn ReadPackedFixedString4096Delta(baseline: crate::Unity::Collections::FixedString4096Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> crate::Unity::Collections::FixedString4096Bytes;
            inst fn ReadPackedFixedString512Delta(baseline: crate::Unity::Collections::FixedString512Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> crate::Unity::Collections::FixedString512Bytes;
            inst fn ReadPackedFixedString64Delta(baseline: crate::Unity::Collections::FixedString64Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> crate::Unity::Collections::FixedString64Bytes;
            inst fn ReadPackedFixedStringDelta(data: crate::Unity::Collections::NativeArray_1<u8>, baseData: crate::Unity::Collections::NativeArray_1<u8>, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> u16;
            inst fn ReadPackedFixedStringDeltaInternal(data: __il::Gc<__il::Il2CppObject>, maxLength: i32, baseData: __il::Gc<__il::Il2CppObject>, baseLength: u16, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> u16;
            inst fn ReadPackedFloat(model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> f32;
            inst fn ReadPackedFloatDelta(baseline: f32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> f32;
            inst fn ReadPackedInt(model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> i32;
            inst fn ReadPackedIntDelta(baseline: i32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> i32;
            inst fn ReadPackedLong(model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> i64;
            inst fn ReadPackedLongDelta(baseline: i64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> i64;
            inst fn ReadPackedUInt(model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> u32;
            inst fn ReadPackedUIntDelta(baseline: u32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> u32;
            inst fn ReadPackedUIntInternal(maxSymbolLength: i32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> u32;
            inst fn ReadPackedULong(model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> u64;
            inst fn ReadPackedULongDelta(baseline: u64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> u64;
            inst fn ReadRawBits(numbits: i32) -> u32;
            inst fn ReadRawBitsInternal(numbits: i32) -> u32;
            inst fn ReadShort() -> i16;
            inst fn ReadShortNetworkByteOrder() -> i16;
            inst fn ReadUInt() -> u32;
            inst fn ReadUIntNetworkByteOrder() -> u32;
            inst fn ReadULong() -> u64;
            inst fn ReadUShort() -> u16;
            inst fn ReadUShortNetworkByteOrder() -> u16;
            inst fn SeekSet(pos: i32);
            inst fn _ctor(array: crate::Unity::Collections::NativeArray_1<u8>) = ".ctor";
            inst fn get_HasFailedReads() -> bool;
            inst fn get_IsCreated() -> bool;
            static fn get_IsLittleEndian() -> bool;
            inst fn get_Length() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+DataStreamReader+Context")]
cordl_type! {
    #[il2cpp("Unity.Collections", "DataStreamReader/Context", feature = "Unity+Collections+DataStreamReader+Context")]
    struct DataStreamReader_Context {
        fields {
            pub m_ReadByteIndex: i32,
            pub m_BitIndex: i32,
            pub m_BitBuffer: u64,
            pub m_FailedReads: i32,
        }
    }
}
