use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXTransformBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXTransformBinder", feature = "UnityEngine+VFX+Utility+VFXTransformBinder")]
    class VFXTransformBinder: crate::UnityEngine::VFX::Utility::VFXSpaceableBinder, marker = UnityObject {
        fields {
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::Transform>,
            pub Position: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Angles: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Scale: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(7) fn OnEnable();
            inst fn OnValidate();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateSubProperties();
            inst fn _ctor() = ".ctor";
            inst fn get_Property() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Property(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
