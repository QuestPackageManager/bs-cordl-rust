use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DIContainerSignal")]
cordl_type! {
    #[il2cpp("", "DIContainerSignal", feature = "DIContainerSignal")]
    class DIContainerSignal: crate::GlobalNamespace::GenericSignal_1<__il::Gc<crate::Zenject::DiContainer>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
