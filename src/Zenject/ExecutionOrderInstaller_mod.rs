use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ExecutionOrderInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "ExecutionOrderInstaller", feature = "Zenject+ExecutionOrderInstaller")]
    class ExecutionOrderInstaller: crate::Zenject::Installer_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>, __il::Gc<crate::Zenject::ExecutionOrderInstaller>> {
        fields {
            pub _typeOrder: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>,
        }
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New(typeOrder: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(typeOrder: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
