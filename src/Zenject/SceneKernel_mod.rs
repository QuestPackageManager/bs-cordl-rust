use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SceneKernel")]
cordl_type! {
    #[il2cpp("Zenject", "SceneKernel", feature = "Zenject+SceneKernel")]
    class SceneKernel: crate::Zenject::MonoKernel, marker = UnityObject {
        methods {
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
