use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXBinderBase")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXBinderBase", feature = "UnityEngine+VFX+Utility+VFXBinderBase")]
    class VFXBinderBase: crate::UnityEngine::MonoBehaviour, contract = VFXBinderBase_Methods, marker = UnityObject {
        fields {
            pub binder: __il::Gc<crate::UnityEngine::VFX::Utility::VFXPropertyBinder>,
        }
        methods {
            virtual(6) fn Awake();
            abstract(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(8) fn OnDisable();
            virtual(7) fn OnEnable();
            virtual(5) fn Reset();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            abstract(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
        }
    }
}
