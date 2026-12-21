use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CookieParser")]
cordl_type! {
    #[il2cpp("System.Net", "CookieParser", feature = "System+Net+CookieParser")]
    class CookieParser: __il::Il2CppObject {
        fields {
            pub m_tokenizer: __il::Gc<crate::System::Net::CookieTokenizer>,
        }
        methods {
            static fn CheckQuoted(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn Get() -> __il::Gc<crate::System::Net::Cookie>;
            ctor fn New(cookieString: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(cookieString: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
