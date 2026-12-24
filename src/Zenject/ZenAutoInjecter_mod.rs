use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenAutoInjecter")]
cordl_type! {
    #[il2cpp("Zenject", "ZenAutoInjecter", feature = "Zenject+ZenAutoInjecter")]
    class ZenAutoInjecter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _containerSource: crate::Zenject::ZenAutoInjecter_ContainerSources,
            pub _hasInjected: bool,
        }
        types {
            #[cfg(feature = "Zenject+ZenAutoInjecter+ContainerSources")]
            pub ContainerSources = crate::Zenject::ZenAutoInjecter_ContainerSources;
        }
        methods {
            inst fn Awake();
            inst fn Construct();
            inst fn GetContainerForCurrentScene() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn LookupContainer() -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_ContainerSource() -> crate::Zenject::ZenAutoInjecter_ContainerSources;
            inst fn set_ContainerSource(value: crate::Zenject::ZenAutoInjecter_ContainerSources);
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+ZenAutoInjecter+ContainerSources")]
cordl_type! {
    #[il2cpp("Zenject", "ZenAutoInjecter/ContainerSources")]
    enum ZenAutoInjecter_ContainerSources: i32 {
        ProjectContext = 1i32,
        SceneContext = 0i32,
        SearchHierarchy = 2i32,
    }
}
