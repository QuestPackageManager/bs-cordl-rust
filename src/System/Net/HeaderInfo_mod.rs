use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HeaderInfo")]
cordl_type! {
    #[il2cpp("System.Net", "HeaderInfo", feature = "System+Net+HeaderInfo")]
    class HeaderInfo: __il::Il2CppObject {
        fields {
            pub IsRequestRestricted: bool,
            pub IsResponseRestricted: bool,
            pub Parser: __il::Gc<crate::System::Net::HeaderParser>,
            pub HeaderName: __il::Gc<__il::Il2CppString>,
            pub AllowMultiValues: bool,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, requestRestricted: bool, responseRestricted: bool, multi: bool, p: __il::Gc<crate::System::Net::HeaderParser>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, requestRestricted: bool, responseRestricted: bool, multi: bool, p: __il::Gc<crate::System::Net::HeaderParser>) = ".ctor";
        }
    }
}
