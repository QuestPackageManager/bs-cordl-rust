use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SceneContextRegistryAdderAndRemover")]
cordl_type! {
    #[il2cpp("Zenject", "SceneContextRegistryAdderAndRemover", feature = "Zenject+SceneContextRegistryAdderAndRemover")]
    class SceneContextRegistryAdderAndRemover: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _registry: __il::Gc<crate::Zenject::SceneContextRegistry>,
            pub _sceneContext: __il::Gc<crate::Zenject::SceneContext>,
        }
        methods {
            inst fn Dispose();
            inst fn Initialize();
            ctor fn New(sceneContext: __il::Gc<crate::Zenject::SceneContext>, registry: __il::Gc<crate::Zenject::SceneContextRegistry>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(sceneContext: __il::Gc<crate::Zenject::SceneContext>, registry: __il::Gc<crate::Zenject::SceneContextRegistry>) = ".ctor";
        }
    }
}
