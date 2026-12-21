use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PrefabResourceFactory_5")]
cordl_type! {
    #[il2cpp("Zenject", "PrefabResourceFactory`5", feature = "Zenject+PrefabResourceFactory_5")]
    class PrefabResourceFactory_5<P1, P2, P3, P4, T>: __il::Il2CppObject {
        implements {
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_6<__il::Gc<__il::Il2CppString>, P1, P2, P3, P4, T>,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            virtual(5) fn Create(prefabResourceName: __il::Gc<__il::Il2CppString>, param: P1, param2: P2, param3: P3, param4: P4) -> T;
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
        }
    }
}
