use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimationClip")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationClip", feature = "UnityEngine+AnimationClip")]
    class AnimationClip: crate::UnityEngine::Motion, marker = UnityObject {
        methods {
            inst fn AddEvent(evt: __il::Gc<crate::UnityEngine::AnimationEvent>);
            inst fn AddEventInternal(evt: __il::Gc<__il::Il2CppObject>);
            static fn AddEventInternal_Injected(_unity_self: crate::System::IntPtr, evt: __il::Gc<__il::Il2CppObject>);
            inst fn ClearCurves();
            static fn ClearCurves_Injected(_unity_self: crate::System::IntPtr);
            inst fn EnsureQuaternionContinuity();
            static fn EnsureQuaternionContinuity_Injected(_unity_self: crate::System::IntPtr);
            inst fn GetEventsInternal(values: __il::ByRefMut<crate::System::IntPtr>, _cordl_size: __il::ByRefMut<i32>);
            static fn GetEventsInternal_Injected(_unity_self: crate::System::IntPtr, values: __il::ByRefMut<crate::System::IntPtr>, _cordl_size: __il::ByRefMut<i32>);
            static fn Internal_CreateAnimationClip(_cordl_self: __il::Gc<crate::UnityEngine::AnimationClip>);
            ctor fn New();
            static fn SampleAnimation_AnimationClip_f32_WrapMode1(go: __il::Gc<crate::UnityEngine::GameObject>, clip: __il::Gc<crate::UnityEngine::AnimationClip>, inTime: f32, wrapMode: crate::UnityEngine::WrapMode) = "SampleAnimation";
            static fn SampleAnimation_Injected(go: crate::System::IntPtr, clip: crate::System::IntPtr, inTime: f32, wrapMode: crate::UnityEngine::WrapMode);
            inst fn SampleAnimation_f32_0(go: __il::Gc<crate::UnityEngine::GameObject>, _cordl_time: f32) = "SampleAnimation";
            inst fn SetCurve(relativePath: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, propertyName: __il::Gc<__il::Il2CppString>, curve: __il::Gc<crate::UnityEngine::AnimationCurve>);
            static fn SetCurve_Injected(_unity_self: crate::System::IntPtr, relativePath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, _cordl_type: __il::Gc<crate::System::Type>, propertyName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, curve: crate::System::IntPtr);
            inst fn SetEventsInternal(data: __il::Gc<__il::Il2CppObject>, length: i32);
            static fn SetEventsInternal_Injected(_unity_self: crate::System::IntPtr, data: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_empty() -> bool;
            static fn get_empty_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_events() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AnimationEvent>>>;
            inst fn get_frameRate() -> f32;
            static fn get_frameRate_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_hasGenericRootTransform() -> bool;
            static fn get_hasGenericRootTransform_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasMotionCurves() -> bool;
            static fn get_hasMotionCurves_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasMotionFloatCurves() -> bool;
            static fn get_hasMotionFloatCurves_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasRootCurves() -> bool;
            static fn get_hasRootCurves_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasRootMotion() -> bool;
            static fn get_hasRootMotion_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_humanMotion() -> bool;
            static fn get_humanMotion_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_legacy() -> bool;
            static fn get_legacy_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_length() -> f32;
            static fn get_length_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_localBounds() -> crate::UnityEngine::Bounds;
            static fn get_localBounds_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn get_startTime() -> f32;
            static fn get_startTime_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_stopTime() -> f32;
            static fn get_stopTime_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_wrapMode() -> crate::UnityEngine::WrapMode;
            static fn get_wrapMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::WrapMode;
            inst fn set_events(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AnimationEvent>>>);
            inst fn set_frameRate(value: f32);
            static fn set_frameRate_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_legacy(value: bool);
            static fn set_legacy_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_localBounds(value: crate::UnityEngine::Bounds);
            static fn set_localBounds_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Bounds>);
            inst fn set_wrapMode(value: crate::UnityEngine::WrapMode);
            static fn set_wrapMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::WrapMode);
        }
    }
}
