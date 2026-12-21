use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HeaderVariantInfo")]
cordl_type! {
    #[il2cpp("System.Net", "HeaderVariantInfo", feature = "System+Net+HeaderVariantInfo")]
    struct HeaderVariantInfo {
        fields {
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub m_variant: crate::System::Net::CookieVariant,
        }
        methods {
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, variant: crate::System::Net::CookieVariant) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Variant() -> crate::System::Net::CookieVariant;
        }
    }
}
