use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+StringContent")]
cordl_type! {
    #[il2cpp("System.Net.Http", "StringContent", feature = "System+Net+Http+StringContent")]
    class StringContent: crate::System::Net::Http::ByteArrayContent {
        methods {
            static fn GetByteArray(content: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Encoding_Il2CppString1(content: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, mediaType: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString0(content: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Encoding_Il2CppString1(content: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, mediaType: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString0(content: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
