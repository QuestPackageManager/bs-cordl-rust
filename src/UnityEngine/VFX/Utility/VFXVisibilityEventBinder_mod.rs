use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXVisibilityEventBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXVisibilityEventBinder", feature = "UnityEngine+VFX+Utility+VFXVisibilityEventBinder")]
    class VFXVisibilityEventBinder: crate::UnityEngine::VFX::Utility::VFXEventBinderBase, marker = UnityObject {
        fields {
            pub activation: crate::UnityEngine::VFX::Utility::VFXVisibilityEventBinder_Activation,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXVisibilityEventBinder+Activation")]
            pub Activation = crate::UnityEngine::VFX::Utility::VFXVisibilityEventBinder_Activation;
        }
        methods {
            ctor fn New();
            inst fn OnBecameInvisible();
            inst fn OnBecameVisible();
            virtual(5) fn SetEventAttribute(parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXVisibilityEventBinder+Activation")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXVisibilityEventBinder/Activation")]
    enum VFXVisibilityEventBinder_Activation: i32 {
        OnBecameInvisible = 1i32,
        OnBecameVisible = 0i32,
    }
}
