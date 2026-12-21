use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+AnimatorInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "AnimatorInstaller", feature = "Zenject+AnimatorInstaller")]
    class AnimatorInstaller: crate::Zenject::Installer_2<__il::Gc<crate::UnityEngine::Animator>, __il::Gc<crate::Zenject::AnimatorInstaller>> {
        fields {
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
        }
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New(animator: __il::Gc<crate::UnityEngine::Animator>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(animator: __il::Gc<crate::UnityEngine::Animator>) = ".ctor";
        }
    }
}
