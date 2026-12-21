use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+NoTransitionInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "NoTransitionInstaller", feature = "Zenject+NoTransitionInstaller")]
    class NoTransitionInstaller: crate::UnityEngine::MonoBehaviour {
        methods {
            virtual(4) fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            virtual(5) fn PostInstall(container: __il::Gc<crate::Zenject::DiContainer>);
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
