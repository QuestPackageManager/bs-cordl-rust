use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemesSettings")]
cordl_type! {
    #[il2cpp("", "ColorSchemesSettings", feature = "ColorSchemesSettings")]
    class ColorSchemesSettings: __il::Il2CppObject {
        fields {
            pub _colorOverrideType_k__BackingField: crate::GlobalNamespace::ColorSchemesSettings_ColorOverrideType,
            pub _colorSchemesList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>,
            pub _colorSchemesDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ColorScheme>>>,
            pub _selectedColorSchemeId: __il::Gc<__il::Il2CppString>,
            pub _overrideDefaultColors: bool,
        }
        types {
            #[cfg(feature = "ColorSchemesSettings+ColorOverrideType")]
            pub ColorOverrideType = crate::GlobalNamespace::ColorSchemesSettings_ColorOverrideType;
        }
        methods {
            inst fn GetColorSchemeForId(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn GetColorSchemeForIdx(idx: i32) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn GetNumberOfColorSchemes() -> i32;
            inst fn GetOverrideColorScheme() -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn GetSelectedColorScheme() -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn GetSelectedColorSchemeIdx() -> i32;
            ctor fn New_IEnumerable_1_0(colorSchemes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>);
            ctor fn New_IEnumerable_1_1(colorSchemeSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ColorSchemeSO>>>);
            inst fn SetColorSchemeForId(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn ShouldOverrideLightshowColors() -> bool;
            inst fn _ctor_IEnumerable_1_0(colorSchemes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_1(colorSchemeSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ColorSchemeSO>>>) = ".ctor";
            inst fn get_colorOverrideType() -> crate::GlobalNamespace::ColorSchemesSettings_ColorOverrideType;
            inst fn get_overrideDefaultColors() -> bool;
            inst fn get_selectedColorSchemeId() -> __il::Gc<__il::Il2CppString>;
            inst fn set_colorOverrideType(value: crate::GlobalNamespace::ColorSchemesSettings_ColorOverrideType);
            inst fn set_overrideDefaultColors(value: bool);
            inst fn set_selectedColorSchemeId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_ColorSchemesSettings+ColorOverrideType")]
cordl_type! {
    #[il2cpp("", "ColorSchemesSettings/ColorOverrideType")]
    enum ColorSchemesSettings_ColorOverrideType: i32 {
        All = 0i32,
        NotesOnly = 1i32,
    }
}
