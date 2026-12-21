use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ActionInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "ActionInstaller", feature = "Zenject+ActionInstaller")]
    class ActionInstaller: crate::Zenject::Installer_1<__il::Gc<crate::Zenject::ActionInstaller>> {
        fields {
            pub _installMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>,
        }
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New(installMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(installMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) = ".ctor";
        }
    }
}
