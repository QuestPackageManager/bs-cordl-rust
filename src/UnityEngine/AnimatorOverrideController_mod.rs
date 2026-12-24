use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimatorOverrideController")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorOverrideController", feature = "UnityEngine+AnimatorOverrideController")]
    class AnimatorOverrideController: crate::UnityEngine::RuntimeAnimatorController, marker = UnityObject {
        fields {
            pub OnOverrideControllerDirty: __il::Gc<crate::UnityEngine::AnimatorOverrideController_OnOverrideControllerDirtyCallback>,
        }
        types {
            #[cfg(feature = "UnityEngine+AnimatorOverrideController+OnOverrideControllerDirtyCallback")]
            pub OnOverrideControllerDirtyCallback = crate::UnityEngine::AnimatorOverrideController_OnOverrideControllerDirtyCallback;
        }
        methods {
            inst fn ApplyOverrides(overrides: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<crate::UnityEngine::AnimationClip>, __il::Gc<crate::UnityEngine::AnimationClip>>>>);
            static fn Internal_Create(_cordl_self: __il::Gc<crate::UnityEngine::AnimatorOverrideController>, controller: __il::Gc<crate::UnityEngine::RuntimeAnimatorController>);
            static fn Internal_Create_Injected(_cordl_self: __il::Gc<crate::UnityEngine::AnimatorOverrideController>, controller: crate::System::IntPtr);
            ctor fn New(controller: __il::Gc<crate::UnityEngine::RuntimeAnimatorController>);
            static fn OnInvalidateOverrideController(controller: __il::Gc<crate::UnityEngine::AnimatorOverrideController>);
            inst fn SendNotification();
            static fn SendNotification_Injected(_unity_self: crate::System::IntPtr);
            inst fn SetClip(originalClip: __il::Gc<crate::UnityEngine::AnimationClip>, overrideClip: __il::Gc<crate::UnityEngine::AnimationClip>, notify: bool);
            static fn SetClip_Injected(_unity_self: crate::System::IntPtr, originalClip: crate::System::IntPtr, overrideClip: crate::System::IntPtr, notify: bool);
            inst fn _ctor(controller: __il::Gc<crate::UnityEngine::RuntimeAnimatorController>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AnimatorOverrideController+OnOverrideControllerDirtyCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorOverrideController/OnOverrideControllerDirtyCallback", feature = "UnityEngine+AnimatorOverrideController+OnOverrideControllerDirtyCallback")]
    class AnimatorOverrideController_OnOverrideControllerDirtyCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
