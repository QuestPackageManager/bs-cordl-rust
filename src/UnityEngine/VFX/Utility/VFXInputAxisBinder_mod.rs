use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXInputAxisBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXInputAxisBinder", feature = "UnityEngine+VFX+Utility+VFXInputAxisBinder")]
    class VFXInputAxisBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_AxisProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub AxisName: __il::Gc<__il::Il2CppString>,
            pub AccumulateSpeed: f32,
            pub Accumulate: bool,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_AxisProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AxisProperty(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
