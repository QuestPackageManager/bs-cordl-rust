use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXOutputEventArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXOutputEventArgs", feature = "UnityEngine+VFX+VFXOutputEventArgs")]
    struct VFXOutputEventArgs {
        fields {
            pub _nameId_k__BackingField: i32,
            pub _eventAttribute_k__BackingField: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>,
        }
        methods {
            inst fn _ctor(nameId: i32, eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>) = ".ctor";
            inst fn get_eventAttribute() -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            inst fn get_nameId() -> i32;
        }
    }
}
