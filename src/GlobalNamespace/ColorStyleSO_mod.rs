use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorStyleSO")]
cordl_type! {
    #[il2cpp("", "ColorStyleSO", feature = "ColorStyleSO")]
    class ColorStyleSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _colorStyle: __il::Gc<crate::GlobalNamespace::ColorStyle>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorStyle() -> __il::Gc<crate::GlobalNamespace::IReadOnlyColorStyle>;
        }
    }
}
