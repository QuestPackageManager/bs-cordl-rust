use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+NoReflectionHelper")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "NoReflectionHelper", feature = "Mono+Net+Security+NoReflectionHelper")]
    class NoReflectionHelper: __il::Il2CppObject {
        methods {
            static fn GetProvider() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
