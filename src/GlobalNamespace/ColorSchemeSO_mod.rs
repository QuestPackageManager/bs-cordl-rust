use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeSO")]
cordl_type! {
    #[il2cpp("", "ColorSchemeSO", feature = "ColorSchemeSO")]
    class ColorSchemeSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>,
            pub _order: i32,
        }
        methods {
            inst fn LogColorScheme();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorScheme() -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn get_order() -> i32;
        }
    }
}
