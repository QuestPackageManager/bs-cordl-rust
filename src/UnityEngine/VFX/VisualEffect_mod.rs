use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffect")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffect", feature = "UnityEngine+VFX+VisualEffect")]
    class VisualEffect: crate::UnityEngine::Behaviour {
        fields {
            pub m_cachedEventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>,
            pub outputEventReceived: __il::Gc<crate::System::Action_1<crate::UnityEngine::VFX::VFXOutputEventArgs>>,
        }
        methods {
            inst fn CreateVFXEventAttribute() -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            static fn InvokeGetCachedEventAttributeForOutputEvent_Internal(source: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            static fn InvokeOutputEventReceived_Internal(source: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, eventNameId: i32);
            inst fn get_visualEffectAsset() -> __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>;
            static fn get_visualEffectAsset_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
        }
    }
}
