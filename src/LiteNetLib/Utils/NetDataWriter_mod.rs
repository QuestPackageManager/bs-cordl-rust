use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetDataWriter")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetDataWriter", feature = "LiteNetLib+Utils+NetDataWriter")]
    class NetDataWriter: __il::Il2CppObject {
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<u8>>,
            pub _position: i32,
            pub _autoResize: bool,
        }
        consts {
            InitialSize: i32 = 64i32;
        }
        methods {
            inst fn CopyData() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn FromBytes__cordl_bool0(bytes: __il::Gc<__il::Il2CppArray<u8>>, copy: bool) -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter> = "FromBytes";
            static fn FromBytes_i32_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter> = "FromBytes";
            static fn FromString(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>;
            ctor fn New_0();
            ctor fn New__cordl_bool1(autoResize: bool);
            ctor fn New__cordl_bool_i32_2(autoResize: bool, initialSize: i32);
            inst fn PutArray_Array_i32_0(arr: __il::Gc<crate::System::Array>, sz: i32) = "PutArray";
            inst fn PutArray_Il2CppArray1(value: __il::Gc<__il::Il2CppArray<u8>>) = "PutArray";
            inst fn PutArray_Il2CppArray10(value: __il::Gc<__il::Il2CppArray<bool>>) = "PutArray";
            inst fn PutArray_Il2CppArray11(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "PutArray";
            inst fn PutArray_Il2CppArray2(value: __il::Gc<__il::Il2CppArray<f32>>) = "PutArray";
            inst fn PutArray_Il2CppArray3(value: __il::Gc<__il::Il2CppArray<f64>>) = "PutArray";
            inst fn PutArray_Il2CppArray4(value: __il::Gc<__il::Il2CppArray<i64>>) = "PutArray";
            inst fn PutArray_Il2CppArray5(value: __il::Gc<__il::Il2CppArray<u64>>) = "PutArray";
            inst fn PutArray_Il2CppArray6(value: __il::Gc<__il::Il2CppArray<i32>>) = "PutArray";
            inst fn PutArray_Il2CppArray7(value: __il::Gc<__il::Il2CppArray<u32>>) = "PutArray";
            inst fn PutArray_Il2CppArray8(value: __il::Gc<__il::Il2CppArray<u16>>) = "PutArray";
            inst fn PutArray_Il2CppArray9(value: __il::Gc<__il::Il2CppArray<i16>>) = "PutArray";
            inst fn PutArray_Il2CppArray_i32_12(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, maxLength: i32) = "PutArray";
            inst fn PutBytesWithLength_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = "PutBytesWithLength";
            inst fn PutBytesWithLength_i32_i32_0(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = "PutBytesWithLength";
            inst fn PutSBytesWithLength_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<i8>>) = "PutSBytesWithLength";
            inst fn PutSBytesWithLength_i32_i32_0(data: __il::Gc<__il::Il2CppArray<i8>>, offset: i32, length: i32) = "PutSBytesWithLength";
            inst fn Put_IPEndPoint14(endPoint: __il::Gc<crate::System::Net::IPEndPoint>) = "Put";
            inst fn Put_Il2CppArray12(data: __il::Gc<__il::Il2CppArray<u8>>) = "Put";
            inst fn Put_Il2CppArray_i32_i32_11(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = "Put";
            inst fn Put_Il2CppChar6(value: __il::Il2CppChar) = "Put";
            inst fn Put_Il2CppString15(value: __il::Gc<__il::Il2CppString>) = "Put";
            inst fn Put_Il2CppString_i32_16(value: __il::Gc<__il::Il2CppString>, maxLength: i32) = "Put";
            inst fn Put_T17<T>(obj: T) = "Put";
            inst fn Put__cordl_bool13(value: bool) = "Put";
            inst fn Put_f32_0(value: f32) = "Put";
            inst fn Put_f64_1(value: f64) = "Put";
            inst fn Put_i16_8(value: i16) = "Put";
            inst fn Put_i32_4(value: i32) = "Put";
            inst fn Put_i64_2(value: i64) = "Put";
            inst fn Put_i8_9(value: i8) = "Put";
            inst fn Put_u16_7(value: u16) = "Put";
            inst fn Put_u32_5(value: u32) = "Put";
            inst fn Put_u64_3(value: u64) = "Put";
            inst fn Put_u8_10(value: u8) = "Put";
            inst fn Reset_1() = "Reset";
            inst fn Reset_i32_0(_cordl_size: i32) = "Reset";
            inst fn ResizeIfNeed(newSize: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(autoResize: bool) = ".ctor";
            inst fn _ctor__cordl_bool_i32_2(autoResize: bool, initialSize: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Data() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Length() -> i32;
        }
    }
}
