use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AlphaSO")]
cordl_type! {
    #[il2cpp("", "AlphaSO", feature = "AlphaSO")]
    class AlphaSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub alphaValue: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn op_Implicit(obj: __il::Gc<crate::GlobalNamespace::AlphaSO>) -> f32;
        }
    }
}
