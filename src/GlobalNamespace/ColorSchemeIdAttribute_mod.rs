use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeIdAttribute")]
cordl_type! {
    #[il2cpp("", "ColorSchemeIdAttribute", feature = "ColorSchemeIdAttribute")]
    class ColorSchemeIdAttribute: crate::UnityEngine::PropertyAttribute, fields_at = 0x15 {
        fields {
            pub emptyIsAllowed: bool,
            pub emptyExplanation: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(emptyExplanation: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(emptyExplanation: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
