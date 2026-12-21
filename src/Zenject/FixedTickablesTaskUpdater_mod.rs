use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FixedTickablesTaskUpdater")]
cordl_type! {
    #[il2cpp("Zenject", "FixedTickablesTaskUpdater", feature = "Zenject+FixedTickablesTaskUpdater")]
    class FixedTickablesTaskUpdater: crate::Zenject::TaskUpdater_1<__il::Gc<crate::Zenject::IFixedTickable>> {
        methods {
            ctor fn New();
            virtual(4) fn UpdateItem(task: __il::Gc<crate::Zenject::IFixedTickable>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
