use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+RuntimeRemoteClassHandle")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeRemoteClassHandle", feature = "Mono+RuntimeRemoteClassHandle")]
    struct RuntimeRemoteClassHandle {
        fields {
            pub value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn get_ProxyClass() -> crate::Mono::RuntimeClassHandle;
        }
    }
}
