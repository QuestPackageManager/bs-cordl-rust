use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ByteEqualityComparer")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ByteEqualityComparer", feature = "System+Collections+Generic+ByteEqualityComparer")]
    class ByteEqualityComparer: crate::System::Collections::Generic::EqualityComparer_1<u8> {
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(8) fn Equals_u8_u8_0(x: u8, y: u8) -> bool = "Equals";
            virtual(2) fn GetHashCode_1() -> i32 = "GetHashCode";
            virtual(9) fn GetHashCode_u8_0(b: u8) -> i32 = "GetHashCode";
            virtual(10) fn IndexOf(array: __il::Gc<__il::Il2CppArray<u8>>, value: u8, startIndex: i32, count: i32) -> i32;
            virtual(11) fn LastIndexOf(array: __il::Gc<__il::Il2CppArray<u8>>, value: u8, startIndex: i32, count: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
