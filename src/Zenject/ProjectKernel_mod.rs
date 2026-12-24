use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ProjectKernel")]
cordl_type! {
    #[il2cpp("Zenject", "ProjectKernel", feature = "Zenject+ProjectKernel")]
    class ProjectKernel: crate::Zenject::MonoKernel, marker = UnityObject {
        fields {
            pub _settings: __il::Gc<crate::Zenject::ZenjectSettings>,
            pub _contextRegistry: __il::Gc<crate::Zenject::SceneContextRegistry>,
        }
        methods {
            inst fn DestroyEverythingInOrder();
            inst fn ForceUnloadAllScenes(immediate: bool);
            ctor fn New();
            inst fn OnApplicationQuit();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter1(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
