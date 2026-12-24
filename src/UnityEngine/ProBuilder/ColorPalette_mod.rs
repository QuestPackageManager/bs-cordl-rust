use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ColorPalette")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ColorPalette", feature = "UnityEngine+ProBuilder+ColorPalette")]
    class ColorPalette: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::UnityEngine::ProBuilder::IHasDefault,
        }
        fields {
            pub _current_k__BackingField: crate::UnityEngine::Color,
            pub m_Colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color>>,
        }
        methods {
            ctor fn New();
            inst fn SetColors(colors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Color>>);
            inst fn SetDefaultValues();
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(i: i32) -> crate::UnityEngine::Color;
            inst fn get_colors() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<crate::UnityEngine::Color>>;
            inst fn get_current() -> crate::UnityEngine::Color;
            inst fn set_Item(i: i32, value: crate::UnityEngine::Color);
            inst fn set_current(value: crate::UnityEngine::Color);
        }
    }
}
