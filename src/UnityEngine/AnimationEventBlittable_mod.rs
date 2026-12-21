use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimationEventBlittable")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationEventBlittable", feature = "UnityEngine+AnimationEventBlittable")]
    struct AnimationEventBlittable {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Time: f32,
            pub m_FunctionName: crate::System::IntPtr,
            pub m_StringParameter: crate::System::IntPtr,
            pub m_ObjectReferenceParameter: crate::System::IntPtr,
            pub m_FloatParameter: f32,
            pub m_IntParameter: i32,
            pub m_MessageOptions: i32,
            pub m_Source: crate::UnityEngine::AnimationEventSource,
            pub m_StateSender: crate::System::IntPtr,
            pub m_AnimatorStateInfo: crate::UnityEngine::AnimatorStateInfo,
            pub m_AnimatorClipInfo: crate::UnityEngine::AnimatorClipInfo,
        }
        methods {
            inst fn Dispose();
            static fn DisposeEvents(animationEventBlittableArray: crate::System::IntPtr, _cordl_size: i32);
            static fn FreeEventsInternal(value: crate::System::IntPtr);
            static fn FromAnimationEvent(animationEvent: __il::Gc<crate::UnityEngine::AnimationEvent>) -> crate::UnityEngine::AnimationEventBlittable;
            static fn FromAnimationEvents(animationEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AnimationEvent>>>, animationEventBlittables: __il::Gc<__il::Il2CppObject>);
            static fn PointerToAnimationEvent(animationEventBlittable: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AnimationEvent>;
            static fn PointerToAnimationEvents(animationEventBlittableArray: crate::System::IntPtr, _cordl_size: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AnimationEvent>>>;
            static fn ToAnimationEvent(animationEventBlittable: crate::UnityEngine::AnimationEventBlittable) -> __il::Gc<crate::UnityEngine::AnimationEvent>;
        }
    }
}
