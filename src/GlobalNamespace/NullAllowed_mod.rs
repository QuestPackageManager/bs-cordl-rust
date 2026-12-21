use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NullAllowed")]
cordl_type! {
    #[il2cpp("", "NullAllowed", feature = "NullAllowed")]
    class NullAllowed: crate::UnityEngine::PropertyAttribute {
        fields {
            pub _context: crate::GlobalNamespace::NullAllowed_Context,
        }
        types {
            #[cfg(feature = "NullAllowed+Context")]
            pub Context = crate::GlobalNamespace::NullAllowed_Context;
        }
        methods {
            inst fn IsNullAllowedFor(context: crate::GlobalNamespace::NullAllowed_Context) -> bool;
            ctor fn New(context: crate::GlobalNamespace::NullAllowed_Context);
            inst fn _ctor(context: crate::GlobalNamespace::NullAllowed_Context) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NullAllowed+Context")]
cordl_type! {
    #[il2cpp("", "NullAllowed/Context")]
    enum NullAllowed_Context: i32 {
        Everywhere = 0i32,
        Prefab = 1i32,
    }
}
