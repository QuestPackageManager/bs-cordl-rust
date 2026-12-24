use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+IPropertyCollector")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "IPropertyCollector", feature = "UnityEngine+Timeline+IPropertyCollector")]
    interface IPropertyCollector, contract = IPropertyCollector_Methods {
        methods {
            virtual(2) fn AddFromClip_AnimationClip0(clip: __il::Gc<crate::UnityEngine::AnimationClip>) = "AddFromClip";
            virtual(6) fn AddFromClip_GameObject_AnimationClip1(obj: __il::Gc<crate::UnityEngine::GameObject>, clip: __il::Gc<crate::UnityEngine::AnimationClip>) = "AddFromClip";
            virtual(7) fn AddFromClips_GameObject_IEnumerable_1_1(obj: __il::Gc<crate::UnityEngine::GameObject>, clips: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::AnimationClip>>>) = "AddFromClips";
            virtual(3) fn AddFromClips_IEnumerable_1_0(clips: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::AnimationClip>>>) = "AddFromClips";
            virtual(11) fn AddFromComponent(obj: __il::Gc<crate::UnityEngine::GameObject>, component: __il::Gc<crate::UnityEngine::Component>);
            virtual(10) fn AddFromName_Component_Il2CppString4(component: __il::Gc<crate::UnityEngine::Component>, name: __il::Gc<__il::Il2CppString>) = "AddFromName";
            virtual(8) fn AddFromName_GameObject_Il2CppString2<T>(obj: __il::Gc<crate::UnityEngine::GameObject>, name: __il::Gc<__il::Il2CppString>) = "AddFromName";
            virtual(9) fn AddFromName_GameObject_Il2CppString3(obj: __il::Gc<crate::UnityEngine::GameObject>, name: __il::Gc<__il::Il2CppString>) = "AddFromName";
            virtual(4) fn AddFromName_Il2CppString0<T>(name: __il::Gc<__il::Il2CppString>) = "AddFromName";
            virtual(5) fn AddFromName_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = "AddFromName";
            virtual(12) fn AddObjectProperties(obj: __il::Gc<crate::UnityEngine::Object>, clip: __il::Gc<crate::UnityEngine::AnimationClip>);
            virtual(1) fn PopActiveGameObject();
            virtual(0) fn PushActiveGameObject(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
