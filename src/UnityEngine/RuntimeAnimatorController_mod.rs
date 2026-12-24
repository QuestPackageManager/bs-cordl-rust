use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RuntimeAnimatorController")]
cordl_type! {
    #[il2cpp("UnityEngine", "RuntimeAnimatorController", feature = "UnityEngine+RuntimeAnimatorController")]
    class RuntimeAnimatorController: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_animationClips() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AnimationClip>>>;
            static fn get_animationClips_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AnimationClip>>>;
        }
    }
}
