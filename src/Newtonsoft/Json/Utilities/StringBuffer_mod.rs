use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+StringBuffer")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "StringBuffer", feature = "Newtonsoft+Json+Utilities+StringBuffer")]
    struct StringBuffer {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _position: i32,
        }
        methods {
            inst fn Append_Il2CppArray_i32_i32_1(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>, buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, count: i32) = "Append";
            inst fn Append_Il2CppChar0(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>, value: __il::Il2CppChar) = "Append";
            inst fn Clear(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>);
            inst fn EnsureSize(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>, appendLength: i32);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_i32_i32_1(start: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_IArrayPool_1_i32_0(bufferPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>, initalSize: i32) = ".ctor";
            inst fn _ctor_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = ".ctor";
            inst fn get_InternalBuffer() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Position() -> i32;
            inst fn set_Position(value: i32);
        }
    }
}
