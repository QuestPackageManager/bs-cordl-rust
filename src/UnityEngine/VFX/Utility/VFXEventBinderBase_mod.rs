use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXEventBinderBase")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXEventBinderBase", feature = "UnityEngine+VFX+Utility+VFXEventBinderBase")]
    class VFXEventBinderBase: crate::UnityEngine::MonoBehaviour, contract = VFXEventBinderBase_Methods, marker = UnityObject {
        fields {
            pub target: __il::Gc<crate::UnityEngine::VFX::VisualEffect>,
            pub EventName: __il::Gc<__il::Il2CppString>,
            pub eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>,
        }
        methods {
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn OnValidate();
            inst fn SendEventToVisualEffect(parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            abstract(5) fn SetEventAttribute(parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn UpdateCacheEventAttribute();
            inst fn _ctor() = ".ctor";
        }
    }
}
