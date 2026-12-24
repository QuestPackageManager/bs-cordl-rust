use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBitMaskUtil")]
cordl_type! {
    #[il2cpp("", "IBitMaskUtil", feature = "IBitMaskUtil")]
    class IBitMaskUtil: __il::Il2CppObject {
        methods {
            static fn FromBytes<T>(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> T;
            static fn GetBase64Char(digit: u64) -> __il::Il2CppChar;
            static fn GetBase64Digit(c: __il::Il2CppChar) -> u32;
            static fn GetHexDigit(c: __il::Il2CppChar) -> u32;
            static fn NumberOfSetBits<T>(bitMask: T) -> i32;
            static fn ToBytes<T>(bitMask: T) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ToShortString<T>(bitMask: T) -> __il::Gc<__il::Il2CppString>;
            static fn TryParse_ByRefMut0<T>(stringSerializedMask: __il::Gc<__il::Il2CppString>, bitMask: __il::ByRefMut<T>) -> bool = "TryParse";
            static fn TryParse_i32_i32_ByRefMut1<T>(stringSerializedMask: __il::Gc<__il::Il2CppString>, offset: i32, length: i32, bitMask: __il::ByRefMut<T>) -> bool = "TryParse";
        }
    }
}
