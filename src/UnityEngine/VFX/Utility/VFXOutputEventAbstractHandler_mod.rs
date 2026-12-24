use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXOutputEventAbstractHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXOutputEventAbstractHandler", feature = "UnityEngine+VFX+Utility+VFXOutputEventAbstractHandler")]
    class VFXOutputEventAbstractHandler: crate::UnityEngine::MonoBehaviour, contract = VFXOutputEventAbstractHandler_Methods, marker = UnityObject {
        fields {
            pub executeInEditor: bool,
            pub outputEvent: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub _m_VisualEffect_k__BackingField: __il::Gc<crate::UnityEngine::VFX::VisualEffect>,
        }
        methods {
            ctor fn New();
            virtual(6) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn OnOutputEventRecieved(args: crate::UnityEngine::VFX::VFXOutputEventArgs);
            abstract(7) fn OnVFXOutputEvent(eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_canExecuteInEditor() -> bool;
            inst fn get_m_VisualEffect() -> __il::Gc<crate::UnityEngine::VFX::VisualEffect>;
            inst fn set_m_VisualEffect(value: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
        }
    }
}
