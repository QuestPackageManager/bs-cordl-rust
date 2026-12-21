use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+EncodingTable")]
cordl_type! {
    #[il2cpp("System.Globalization", "EncodingTable", feature = "System+Globalization+EncodingTable")]
    class EncodingTable: __il::Il2CppObject {
        methods {
            static fn ENC(name: __il::Gc<__il::Il2CppString>, cp: u16) -> crate::System::Globalization::InternalEncodingDataItem;
            static fn GetCodePageDataItem(codepage: i32) -> __il::Gc<crate::System::Globalization::CodePageDataItem>;
            static fn GetCodePageFromName(name: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetNumEncodingItems() -> i32;
            static fn MapCodePageDataItem(cp: u16, fcp: u16, names: __il::Gc<__il::Il2CppString>, flags: u32) -> crate::System::Globalization::InternalCodePageDataItem;
            static fn internalGetCodePageFromName(name: __il::Gc<__il::Il2CppString>) -> i32;
        }
    }
}
