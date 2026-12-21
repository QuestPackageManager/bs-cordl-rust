use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeConverter")]
cordl_type! {
    #[il2cpp("", "ColorSchemeConverter", feature = "ColorSchemeConverter")]
    class ColorSchemeConverter: __il::Il2CppObject {
        methods {
            static fn FromNetSerializable(serialized: crate::GlobalNamespace::ColorSchemeNetSerializable) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
        }
    }
}
