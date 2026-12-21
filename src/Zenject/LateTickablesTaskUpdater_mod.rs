use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+LateTickablesTaskUpdater")]
cordl_type! {
    #[il2cpp("Zenject", "LateTickablesTaskUpdater", feature = "Zenject+LateTickablesTaskUpdater")]
    class LateTickablesTaskUpdater: crate::Zenject::TaskUpdater_1<__il::Gc<crate::Zenject::ILateTickable>> {
        methods {
            ctor fn New();
            virtual(4) fn UpdateItem(task: __il::Gc<crate::Zenject::ILateTickable>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
