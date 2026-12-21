use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Error")]
cordl_type! {
    #[il2cpp("System.Linq", "Error", feature = "System+Linq+Error")]
    class Error: __il::Il2CppObject {
        methods {
            static fn ArgumentNull(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn ArgumentOutOfRange(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn MoreThanOneElement() -> __il::Gc<crate::System::Exception>;
            static fn MoreThanOneMatch() -> __il::Gc<crate::System::Exception>;
            static fn NoElements() -> __il::Gc<crate::System::Exception>;
            static fn NoMatch() -> __il::Gc<crate::System::Exception>;
            static fn NotSupported() -> __il::Gc<crate::System::Exception>;
        }
    }
}
