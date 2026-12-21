use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ExceptionExtensions")]
cordl_type! {
    #[il2cpp("", "ExceptionExtensions", feature = "ExceptionExtensions")]
    class ExceptionExtensions: __il::Il2CppObject {
        methods {
            static fn GenerateFullStackMessage(e: __il::Gc<crate::System::Exception>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
