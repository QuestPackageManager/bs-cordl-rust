use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DisallowMultipleRendererFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DisallowMultipleRendererFeature", feature = "UnityEngine+Rendering+Universal+DisallowMultipleRendererFeature")]
    class DisallowMultipleRendererFeature: crate::System::Attribute {
        fields {
            pub _customTitle_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(customTitle: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(customTitle: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_customTitle() -> __il::Gc<__il::Il2CppString>;
            inst fn set_customTitle(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
