use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+FastBitConverter")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "FastBitConverter", feature = "LiteNetLib+Utils+FastBitConverter")]
    class FastBitConverter: __il::Il2CppObject {
        types {
            #[cfg(feature = "LiteNetLib+Utils+FastBitConverter+ConverterHelperDouble")]
            pub ConverterHelperDouble = crate::LiteNetLib::Utils::FastBitConverter_ConverterHelperDouble;
            #[cfg(feature = "LiteNetLib+Utils+FastBitConverter+ConverterHelperFloat")]
            pub ConverterHelperFloat = crate::LiteNetLib::Utils::FastBitConverter_ConverterHelperFloat;
        }
        methods {
            static fn GetBytes_f32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: f32) = "GetBytes";
            static fn GetBytes_f64_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: f64) = "GetBytes";
            static fn GetBytes_i16_2(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: i16) = "GetBytes";
            static fn GetBytes_i32_4(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: i32) = "GetBytes";
            static fn GetBytes_i64_6(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: i64) = "GetBytes";
            static fn GetBytes_u16_3(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: u16) = "GetBytes";
            static fn GetBytes_u32_5(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: u32) = "GetBytes";
            static fn GetBytes_u64_7(bytes: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, value: u64) = "GetBytes";
            static fn WriteLittleEndian_i16_2(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, data: i16) = "WriteLittleEndian";
            static fn WriteLittleEndian_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, data: i32) = "WriteLittleEndian";
            static fn WriteLittleEndian_u64_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, data: u64) = "WriteLittleEndian";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+FastBitConverter+ConverterHelperDouble")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "FastBitConverter/ConverterHelperDouble", feature = "LiteNetLib+Utils+FastBitConverter+ConverterHelperDouble")]
    struct FastBitConverter_ConverterHelperDouble, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            safe fn Along, set_Along: u64 = 0x0;
            safe fn Adouble, set_Adouble: f64 = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+FastBitConverter+ConverterHelperFloat")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "FastBitConverter/ConverterHelperFloat", feature = "LiteNetLib+Utils+FastBitConverter+ConverterHelperFloat")]
    struct FastBitConverter_ConverterHelperFloat, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<4, u32>,
        }
        accessors {
            safe fn Aint, set_Aint: i32 = 0x0;
            safe fn Afloat, set_Afloat: f32 = 0x0;
        }
    }
}
