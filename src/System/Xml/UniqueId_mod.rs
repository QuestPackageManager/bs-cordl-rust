use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+UniqueId")]
cordl_type! {
    #[il2cpp("System.Xml", "UniqueId", feature = "System+Xml+UniqueId")]
    class UniqueId: __il::Il2CppObject {
        fields {
            pub idLow: i64,
            pub idHigh: i64,
            pub s: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Il2CppArray_i32_0(guid: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            ctor fn New_Il2CppString1(value: __il::Gc<__il::Il2CppString>);
            inst fn ToCharArray(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetGuid(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool;
            inst fn UnsafeDecode(char2val: __il::Gc<__il::Il2CppObject>, ch1: __il::Il2CppChar, ch2: __il::Il2CppChar) -> i32;
            inst fn UnsafeEncode(val2char: __il::Gc<__il::Il2CppObject>, b: u8, pch: __il::Gc<__il::Il2CppObject>);
            inst fn UnsafeGetInt32(pb: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn UnsafeGetInt64(pb: __il::Gc<__il::Il2CppObject>) -> i64;
            inst fn UnsafeParse(chars: __il::Gc<__il::Il2CppObject>, charCount: i32);
            inst fn UnsafeSetInt32(value: i32, pb: __il::Gc<__il::Il2CppObject>);
            inst fn UnsafeSetInt64(value: i64, pb: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_Il2CppArray_i32_0(guid: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            inst fn _ctor_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CharArrayLength() -> i32;
            inst fn get_IsGuid() -> bool;
            static fn op_Equality(id1: __il::Gc<crate::System::Xml::UniqueId>, id2: __il::Gc<crate::System::Xml::UniqueId>) -> bool;
        }
    }
}
