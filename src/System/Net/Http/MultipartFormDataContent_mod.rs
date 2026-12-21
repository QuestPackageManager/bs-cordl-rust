use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+MultipartFormDataContent")]
cordl_type! {
    #[il2cpp("System.Net.Http", "MultipartFormDataContent", feature = "System+Net+Http+MultipartFormDataContent")]
    class MultipartFormDataContent: crate::System::Net::Http::MultipartContent {
        methods {
            inst fn AddContentDisposition(content: __il::Gc<crate::System::Net::Http::HttpContent>, name: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>);
            virtual(11) fn Add_HttpContent0(content: __il::Gc<crate::System::Net::Http::HttpContent>) = "Add";
            inst fn Add_Il2CppString_Il2CppString1(content: __il::Gc<crate::System::Net::Http::HttpContent>, name: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>) = "Add";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
