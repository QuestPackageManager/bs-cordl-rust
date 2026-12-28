use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenjectBinding")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectBinding", feature = "Zenject+ZenjectBinding")]
    class ZenjectBinding: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _components: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>>,
            pub _identifier: __il::Gc<__il::Il2CppString>,
            pub _useSceneContext: bool,
            pub _ifNotBound: bool,
            pub _context: __il::Gc<crate::Zenject::Context>,
            pub _bindType: crate::Zenject::ZenjectBinding_BindTypes,
        }
        types {
            #[cfg(feature = "Zenject+ZenjectBinding+BindTypes")]
            pub BindTypes = crate::Zenject::ZenjectBinding_BindTypes;
        }
        methods {
            ctor fn New();
            inst fn Start();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_BindType() -> crate::Zenject::ZenjectBinding_BindTypes;
            inst fn get_Components() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>>;
            inst fn get_Context() -> __il::Gc<crate::Zenject::Context>;
            inst fn get_Identifier() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IfNotBound() -> bool;
            inst fn get_UseSceneContext() -> bool;
            inst fn set_Context(value: __il::Gc<crate::Zenject::Context>);
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+ZenjectBinding+BindTypes")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectBinding/BindTypes")]
    enum ZenjectBinding_BindTypes: i32 {
        _cordl_Self = 0i32 => "Self",
        AllInterfaces = 1i32,
        AllInterfacesAndSelf = 2i32,
        BaseType = 3i32,
    }
}
