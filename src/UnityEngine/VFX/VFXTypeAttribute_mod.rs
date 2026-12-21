use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXTypeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXTypeAttribute", feature = "UnityEngine+VFX+VFXTypeAttribute")]
    class VFXTypeAttribute: crate::System::Attribute {
        fields {
            pub _usages_k__BackingField: crate::UnityEngine::VFX::VFXTypeAttribute_Usage,
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VFXTypeAttribute+Usage")]
            pub Usage = crate::UnityEngine::VFX::VFXTypeAttribute_Usage;
        }
        methods {
            ctor fn New(usages: crate::UnityEngine::VFX::VFXTypeAttribute_Usage, name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(usages: crate::UnityEngine::VFX::VFXTypeAttribute_Usage, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_usages() -> crate::UnityEngine::VFX::VFXTypeAttribute_Usage;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_usages(value: crate::UnityEngine::VFX::VFXTypeAttribute_Usage);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXTypeAttribute+Usage")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXTypeAttribute/Usage")]
    enum VFXTypeAttribute_Usage: i32 {
        Default = 1i32,
        ExcludeFromProperty = 4i32,
        GraphicsBuffer = 2i32,
    }
}
