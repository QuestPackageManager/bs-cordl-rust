use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetDataReader")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetDataReader", feature = "LiteNetLib+Utils+NetDataReader")]
    class NetDataReader: __il::Il2CppObject {
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<u8>>,
            pub _position: i32,
            pub _dataSize: i32,
            pub _offset: i32,
        }
        methods {
            inst fn Clear();
            inst fn Get<T>() -> T;
            inst fn GetBool() -> bool;
            inst fn GetBoolArray() -> __il::Gc<__il::Il2CppArray<bool>>;
            inst fn GetByte() -> u8;
            inst fn GetByteArray() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetBytesWithLength() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetBytes_Il2CppArray_i32_1(destination: __il::Gc<__il::Il2CppArray<u8>>, count: i32) = "GetBytes";
            inst fn GetBytes_i32_0(destination: __il::Gc<__il::Il2CppArray<u8>>, start: i32, count: i32) = "GetBytes";
            inst fn GetChar() -> __il::Il2CppChar;
            inst fn GetDouble() -> f64;
            inst fn GetDoubleArray() -> __il::Gc<__il::Il2CppArray<f64>>;
            inst fn GetFloat() -> f32;
            inst fn GetFloatArray() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn GetInt() -> i32;
            inst fn GetIntArray() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetLong() -> i64;
            inst fn GetLongArray() -> __il::Gc<__il::Il2CppArray<i64>>;
            inst fn GetNetEndPoint() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn GetRemainingBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRemainingBytesSegment() -> crate::System::ArraySegment_1<u8>;
            inst fn GetSByte() -> i8;
            inst fn GetSBytesWithLength() -> __il::Gc<__il::Il2CppArray<i8>>;
            inst fn GetShort() -> i16;
            inst fn GetShortArray() -> __il::Gc<__il::Il2CppArray<i16>>;
            inst fn GetStringArray_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetStringArray";
            inst fn GetStringArray_i32_1(maxStringLength: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetStringArray";
            inst fn GetString_1() -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetString_i32_0(maxLength: i32) -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetUInt() -> u32;
            inst fn GetUIntArray() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn GetULong() -> u64;
            inst fn GetULongArray() -> __il::Gc<__il::Il2CppArray<u64>>;
            inst fn GetUShort() -> u16;
            inst fn GetUShortArray() -> __il::Gc<__il::Il2CppArray<u16>>;
            ctor fn New_0();
            ctor fn New_Il2CppArray1(source: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_2(source: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            ctor fn New_Il2CppArray_i32_i32_3(source: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, maxSize: i32);
            inst fn PeekBool() -> bool;
            inst fn PeekByte() -> u8;
            inst fn PeekChar() -> __il::Il2CppChar;
            inst fn PeekDouble() -> f64;
            inst fn PeekFloat() -> f32;
            inst fn PeekInt() -> i32;
            inst fn PeekLong() -> i64;
            inst fn PeekSByte() -> i8;
            inst fn PeekShort() -> i16;
            inst fn PeekString_1() -> __il::Gc<__il::Il2CppString> = "PeekString";
            inst fn PeekString_i32_0(maxLength: i32) -> __il::Gc<__il::Il2CppString> = "PeekString";
            inst fn PeekUInt() -> u32;
            inst fn PeekULong() -> u64;
            inst fn PeekUShort() -> u16;
            inst fn SetSource_Il2CppArray1(source: __il::Gc<__il::Il2CppArray<u8>>) = "SetSource";
            inst fn SetSource_Il2CppArray_i32_2(source: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = "SetSource";
            inst fn SetSource_Il2CppArray_i32_i32_3(source: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, maxSize: i32) = "SetSource";
            inst fn SetSource_NetDataWriter0(dataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) = "SetSource";
            inst fn SkipBytes(count: i32);
            inst fn TryGetBool(result: __il::ByRefMut<bool>) -> bool;
            inst fn TryGetByte(result: __il::ByRefMut<u8>) -> bool;
            inst fn TryGetBytesWithLength(result: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>) -> bool;
            inst fn TryGetChar(result: __il::ByRefMut<__il::Il2CppChar>) -> bool;
            inst fn TryGetDouble(result: __il::ByRefMut<f64>) -> bool;
            inst fn TryGetFloat(result: __il::ByRefMut<f32>) -> bool;
            inst fn TryGetInt(result: __il::ByRefMut<i32>) -> bool;
            inst fn TryGetLong(result: __il::ByRefMut<i64>) -> bool;
            inst fn TryGetSByte(result: __il::ByRefMut<i8>) -> bool;
            inst fn TryGetShort(result: __il::ByRefMut<i16>) -> bool;
            inst fn TryGetString(result: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryGetStringArray(result: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>) -> bool;
            inst fn TryGetUInt(result: __il::ByRefMut<u32>) -> bool;
            inst fn TryGetULong(result: __il::ByRefMut<u64>) -> bool;
            inst fn TryGetUShort(result: __il::ByRefMut<u16>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(source: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_2(source: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_3(source: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, maxSize: i32) = ".ctor";
            inst fn get_AvailableBytes() -> i32;
            inst fn get_EndOfData() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Position() -> i32;
            inst fn get_RawData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_RawDataSize() -> i32;
            inst fn get_UserDataOffset() -> i32;
            inst fn get_UserDataSize() -> i32;
        }
    }
}
