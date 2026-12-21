use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimationEvent")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationEvent", feature = "UnityEngine+AnimationEvent")]
    class AnimationEvent: __il::Il2CppObject {
        fields {
            pub m_Time: f32,
            pub m_FunctionName: __il::Gc<__il::Il2CppString>,
            pub m_StringParameter: __il::Gc<__il::Il2CppString>,
            pub m_ObjectReferenceParameter: __il::Gc<crate::UnityEngine::Object>,
            pub m_FloatParameter: f32,
            pub m_IntParameter: i32,
            pub m_MessageOptions: i32,
            pub m_Source: crate::UnityEngine::AnimationEventSource,
            pub m_StateSender: __il::Gc<crate::UnityEngine::AnimationState>,
            pub m_AnimatorStateInfo: crate::UnityEngine::AnimatorStateInfo,
            pub m_AnimatorClipInfo: crate::UnityEngine::AnimatorClipInfo,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
