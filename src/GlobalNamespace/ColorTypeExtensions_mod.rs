use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorTypeExtensions")]
cordl_type! {
    #[il2cpp("", "ColorTypeExtensions", feature = "ColorTypeExtensions")]
    class ColorTypeExtensions: __il::Il2CppObject {
        methods {
            static fn Opposite(colorType: crate::GlobalNamespace::ColorType) -> crate::GlobalNamespace::ColorType;
        }
    }
}
