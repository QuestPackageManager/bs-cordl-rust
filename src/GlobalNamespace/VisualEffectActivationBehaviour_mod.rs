use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VisualEffectActivationBehaviour")]
cordl_type! {
    #[il2cpp("", "VisualEffectActivationBehaviour", feature = "VisualEffectActivationBehaviour")]
    class VisualEffectActivationBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub onClipEnter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub onClipExit: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub clipEnterEventAttributes: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::VisualEffectActivationBehaviour_EventState>>,
            pub clipExitEventAttributes: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::VisualEffectActivationBehaviour_EventState>>,
        }
        types {
            #[cfg(feature = "VisualEffectActivationBehaviour+AttributeType")]
            pub AttributeType = crate::GlobalNamespace::VisualEffectActivationBehaviour_AttributeType;
            #[cfg(feature = "VisualEffectActivationBehaviour+EventState")]
            pub EventState = crate::GlobalNamespace::VisualEffectActivationBehaviour_EventState;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VisualEffectActivationBehaviour+AttributeType")]
cordl_type! {
    #[il2cpp("", "VisualEffectActivationBehaviour/AttributeType")]
    enum VisualEffectActivationBehaviour_AttributeType: i32 {
        Boolean = 17i32,
        Float = 1i32,
        Float2 = 2i32,
        Float3 = 3i32,
        Float4 = 4i32,
        Int32 = 5i32,
        Uint32 = 6i32,
    }
}
#[cfg(feature = "cordl_class_VisualEffectActivationBehaviour+EventState")]
cordl_type! {
    #[il2cpp("", "VisualEffectActivationBehaviour/EventState", feature = "VisualEffectActivationBehaviour+EventState")]
    struct VisualEffectActivationBehaviour_EventState {
        fields {
            pub attribute: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub _cordl_type: crate::GlobalNamespace::VisualEffectActivationBehaviour_AttributeType,
            pub values: __il::Gc<__il::Il2CppArray<f32>>,
        }
    }
}
