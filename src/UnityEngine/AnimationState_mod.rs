use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimationState")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationState", feature = "UnityEngine+AnimationState")]
    class AnimationState: crate::UnityEngine::TrackedReference {
        types {
            #[cfg(feature = "UnityEngine+AnimationState+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::AnimationState_BindingsMarshaller;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            static fn get_clip_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn set_normalizedTime(value: f32);
            static fn set_normalizedTime_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_speed(value: f32);
            static fn set_speed_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_time(value: f32);
            static fn set_time_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AnimationState+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationState/BindingsMarshaller", feature = "UnityEngine+AnimationState+BindingsMarshaller")]
    class AnimationState_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(animationState: __il::Gc<crate::UnityEngine::AnimationState>) -> crate::System::IntPtr;
        }
    }
}
