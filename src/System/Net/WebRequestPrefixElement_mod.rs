use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebRequestPrefixElement")]
cordl_type! {
    #[il2cpp("System.Net", "WebRequestPrefixElement", feature = "System+Net+WebRequestPrefixElement")]
    class WebRequestPrefixElement: __il::Il2CppObject {
        fields {
            pub Prefix: __il::Gc<__il::Il2CppString>,
            pub creator: __il::Gc<crate::System::Net::IWebRequestCreate>,
            pub creatorType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(P: __il::Gc<__il::Il2CppString>, C: __il::Gc<crate::System::Net::IWebRequestCreate>);
            inst fn _ctor(P: __il::Gc<__il::Il2CppString>, C: __il::Gc<crate::System::Net::IWebRequestCreate>) = ".ctor";
            inst fn get_Creator() -> __il::Gc<crate::System::Net::IWebRequestCreate>;
            inst fn set_Creator(value: __il::Gc<crate::System::Net::IWebRequestCreate>);
        }
    }
}
