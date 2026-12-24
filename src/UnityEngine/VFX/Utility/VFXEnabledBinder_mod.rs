use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXEnabledBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXEnabledBinder", feature = "UnityEngine+VFX+Utility+VFXEnabledBinder")]
    class VFXEnabledBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub check: crate::UnityEngine::VFX::Utility::VFXEnabledBinder_Check,
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::GameObject>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXEnabledBinder+Check")]
            pub Check = crate::UnityEngine::VFX::Utility::VFXEnabledBinder_Check;
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_Property() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Property(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXEnabledBinder+Check")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXEnabledBinder/Check")]
    enum VFXEnabledBinder_Check: i32 {
        ActiveInHierarchy = 0i32,
        ActiveSelf = 1i32,
    }
}
