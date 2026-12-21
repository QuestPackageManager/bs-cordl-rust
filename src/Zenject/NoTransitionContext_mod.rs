use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+NoTransitionContext")]
cordl_type! {
    #[il2cpp("Zenject", "NoTransitionContext", feature = "Zenject+NoTransitionContext")]
    class NoTransitionContext: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _noScenesTransitionInstaller: __il::Gc<crate::Zenject::NoTransitionInstaller>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_installMethod() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>;
            inst fn get_postInstallMethod() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>;
        }
    }
}
