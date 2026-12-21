use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+DataStreamWriter")]
cordl_type! {
    #[il2cpp("Unity.Collections", "DataStreamWriter", feature = "Unity+Collections+DataStreamWriter")]
    struct DataStreamWriter {
        fields {
            pub m_Data: crate::Unity::Collections::DataStreamWriter_StreamData,
            pub m_SendHandleData: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "Unity+Collections+DataStreamWriter+StreamData")]
            pub StreamData = crate::Unity::Collections::DataStreamWriter_StreamData;
        }
        methods {
            inst fn AsNativeArray() -> crate::Unity::Collections::NativeArray_1<u8>;
            static fn ByteSwap_i16_0(val: i16) -> i16 = "ByteSwap";
            static fn ByteSwap_i32_1(val: i32) -> i32 = "ByteSwap";
            static fn CheckAllocator(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn CheckBits(value: u32, numBits: i32);
            inst fn CheckRead();
            inst fn CheckWrite();
            inst fn Clear();
            inst fn Flush();
            inst fn FlushBits();
            static fn Initialize(_cordl_self: __il::ByRefMut<crate::Unity::Collections::DataStreamWriter>, data: crate::Unity::Collections::NativeArray_1<u8>);
            inst fn SyncBitData();
            inst fn WriteByte(value: u8) -> bool;
            inst fn WriteBytesInternal(data: __il::Gc<__il::Il2CppObject>, bytes: i32) -> bool;
            inst fn WriteBytes_NativeArray_1_0(value: crate::Unity::Collections::NativeArray_1<u8>) -> bool = "WriteBytes";
            inst fn WriteBytes_Span_1_1(value: crate::System::Span_1<u8>) -> bool = "WriteBytes";
            inst fn WriteDouble(value: f64) -> bool;
            inst fn WriteFixedString128(str: crate::Unity::Collections::FixedString128Bytes) -> bool;
            inst fn WriteFixedString32(str: crate::Unity::Collections::FixedString32Bytes) -> bool;
            inst fn WriteFixedString4096(str: crate::Unity::Collections::FixedString4096Bytes) -> bool;
            inst fn WriteFixedString512(str: crate::Unity::Collections::FixedString512Bytes) -> bool;
            inst fn WriteFixedString64(str: crate::Unity::Collections::FixedString64Bytes) -> bool;
            inst fn WriteFloat(value: f32) -> bool;
            inst fn WriteInt(value: i32) -> bool;
            inst fn WriteIntNetworkByteOrder(value: i32) -> bool;
            inst fn WriteLong(value: i64) -> bool;
            inst fn WritePackedDouble(value: f64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedDoubleDelta(value: f64, baseline: f64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFixedString128Delta(str: crate::Unity::Collections::FixedString128Bytes, baseline: crate::Unity::Collections::FixedString128Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFixedString32Delta(str: crate::Unity::Collections::FixedString32Bytes, baseline: crate::Unity::Collections::FixedString32Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFixedString4096Delta(str: crate::Unity::Collections::FixedString4096Bytes, baseline: crate::Unity::Collections::FixedString4096Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFixedString512Delta(str: crate::Unity::Collections::FixedString512Bytes, baseline: crate::Unity::Collections::FixedString512Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFixedString64Delta(str: crate::Unity::Collections::FixedString64Bytes, baseline: crate::Unity::Collections::FixedString64Bytes, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFixedStringDelta(data: __il::Gc<__il::Il2CppObject>, length: u32, baseData: __il::Gc<__il::Il2CppObject>, baseLength: u32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFloat(value: f32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedFloatDelta(value: f32, baseline: f32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedInt(value: i32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedIntDelta(value: i32, baseline: i32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedLong(value: i64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedLongDelta(value: i64, baseline: i64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedUInt(value: u32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedUIntDelta(value: u32, baseline: u32, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedULong(value: u64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WritePackedULongDelta(value: u64, baseline: u64, model: __il::ByRef<crate::Unity::Collections::StreamCompressionModel>) -> bool;
            inst fn WriteRawBits(value: u32, numbits: i32) -> bool;
            inst fn WriteRawBitsInternal(value: u32, numbits: i32);
            inst fn WriteShort(value: i16) -> bool;
            inst fn WriteShortNetworkByteOrder(value: i16) -> bool;
            inst fn WriteUInt(value: u32) -> bool;
            inst fn WriteUIntNetworkByteOrder(value: u32) -> bool;
            inst fn WriteULong(value: u64) -> bool;
            inst fn WriteUShort(value: u16) -> bool;
            inst fn WriteUShortNetworkByteOrder(value: u16) -> bool;
            inst fn _ctor_Il2CppObject_i32_2(data: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn _ctor_NativeArray_1_1(data: crate::Unity::Collections::NativeArray_1<u8>) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle0(length: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_HasFailedWrites() -> bool;
            inst fn get_IsCreated() -> bool;
            static fn get_IsLittleEndian() -> bool;
            inst fn get_Length() -> i32;
            inst fn get_LengthInBits() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+DataStreamWriter+StreamData")]
cordl_type! {
    #[il2cpp("Unity.Collections", "DataStreamWriter/StreamData", feature = "Unity+Collections+DataStreamWriter+StreamData")]
    struct DataStreamWriter_StreamData {
        fields {
            pub buffer: __il::Gc<__il::Il2CppObject>,
            pub length: i32,
            pub capacity: i32,
            pub bitBuffer: u64,
            pub bitIndex: i32,
            pub failedWrites: i32,
        }
    }
}
