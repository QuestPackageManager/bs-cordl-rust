use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DefaultGameObjectKernel")]
cordl_type! {
    #[il2cpp("Zenject", "DefaultGameObjectKernel", feature = "Zenject+DefaultGameObjectKernel")]
    class DefaultGameObjectKernel: crate::Zenject::MonoKernel, marker = UnityObject {
        methods {
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
