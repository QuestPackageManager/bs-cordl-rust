use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+X509Pal")]
cordl_type! {
    #[il2cpp("Mono", "X509Pal", feature = "Mono+X509Pal")]
    class X509Pal: __il::Il2CppObject {
        methods {
            static fn get_Instance() -> __il::Gc<crate::Mono::X509PalImpl>;
        }
    }
}
