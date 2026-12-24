use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Ucs4Decoder3412")]
cordl_type! {
    #[il2cpp("System.Xml", "Ucs4Decoder3412", feature = "System+Xml+Ucs4Decoder3412")]
    class Ucs4Decoder3412: crate::System::Xml::Ucs4Decoder {
        methods {
            virtual(14) fn GetFullChars(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
