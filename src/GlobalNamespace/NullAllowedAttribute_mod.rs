use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NullAllowedAttribute")]
cordl_type! {
    #[il2cpp("", "NullAllowedAttribute", feature = "NullAllowedAttribute")]
    class NullAllowedAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub _context: crate::GlobalNamespace::NullAllowedContext,
        }
        methods {
            inst fn IsNullAllowedFor(context: crate::GlobalNamespace::NullAllowedContext) -> bool;
            ctor fn New(context: crate::GlobalNamespace::NullAllowedContext);
            inst fn _ctor(context: crate::GlobalNamespace::NullAllowedContext) = ".ctor";
        }
    }
}
