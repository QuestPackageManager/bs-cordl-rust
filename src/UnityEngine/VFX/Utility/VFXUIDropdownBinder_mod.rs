use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXUIDropdownBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXUIDropdownBinder", feature = "UnityEngine+VFX+Utility+VFXUIDropdownBinder")]
    class VFXUIDropdownBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::UI::Dropdown>,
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
