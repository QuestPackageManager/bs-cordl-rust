use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticContext")]
cordl_type! {
    #[il2cpp("Zenject", "StaticContext", feature = "Zenject+StaticContext")]
    class StaticContext: __il::Il2CppObject {
        methods {
            static fn Clear();
            static fn NoDomainReloadInit();
            static fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            static fn get_HasContainer() -> bool;
        }
    }
}
