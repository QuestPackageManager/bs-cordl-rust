use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoInstallerUtil")]
cordl_type! {
    #[il2cpp("Zenject", "MonoInstallerUtil", feature = "Zenject+MonoInstallerUtil")]
    class MonoInstallerUtil: __il::Il2CppObject {
        methods {
            static fn CreateInstaller<TInstaller>(resourcePath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::Zenject::DiContainer>) -> TInstaller;
            static fn GetDefaultResourcePath<TInstaller>() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
