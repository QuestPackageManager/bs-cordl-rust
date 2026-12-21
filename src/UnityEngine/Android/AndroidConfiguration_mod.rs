use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidConfiguration")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidConfiguration", feature = "UnityEngine+Android+AndroidConfiguration")]
    class AndroidConfiguration: __il::Il2CppObject {
        fields {
            pub _colorMode_k__BackingField: i32,
            pub _densityDpi_k__BackingField: i32,
            pub _fontScale_k__BackingField: f32,
            pub _fontWeightAdjustment_k__BackingField: i32,
            pub _keyboard_k__BackingField: crate::UnityEngine::Android::AndroidKeyboard,
            pub _hardKeyboardHidden_k__BackingField: crate::UnityEngine::Android::AndroidHardwareKeyboardHidden,
            pub _keyboardHidden_k__BackingField: crate::UnityEngine::Android::AndroidKeyboardHidden,
            pub _mobileCountryCode_k__BackingField: i32,
            pub _mobileNetworkCode_k__BackingField: i32,
            pub _navigation_k__BackingField: crate::UnityEngine::Android::AndroidNavigation,
            pub _navigationHidden_k__BackingField: crate::UnityEngine::Android::AndroidNavigationHidden,
            pub _orientation_k__BackingField: crate::UnityEngine::Android::AndroidOrientation,
            pub _screenHeightDp_k__BackingField: i32,
            pub _screenWidthDp_k__BackingField: i32,
            pub _smallestScreenWidthDp_k__BackingField: i32,
            pub _screenLayout_k__BackingField: i32,
            pub _touchScreen_k__BackingField: crate::UnityEngine::Android::AndroidTouchScreen,
            pub _uiMode_k__BackingField: i32,
            pub _primaryLocaleCountry_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _primaryLocaleLanguage_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_colorMode() -> i32;
            inst fn get_colorModeHdr() -> crate::UnityEngine::Android::AndroidColorModeHdr;
            inst fn get_colorModeWideColorGamut() -> crate::UnityEngine::Android::AndroidColorModeWideColorGamut;
            inst fn get_densityDpi() -> i32;
            inst fn get_fontScale() -> f32;
            inst fn get_fontWeightAdjustment() -> i32;
            inst fn get_hardKeyboardHidden() -> crate::UnityEngine::Android::AndroidHardwareKeyboardHidden;
            inst fn get_keyboard() -> crate::UnityEngine::Android::AndroidKeyboard;
            inst fn get_keyboardHidden() -> crate::UnityEngine::Android::AndroidKeyboardHidden;
            inst fn get_locales() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Android::AndroidLocale>>>;
            inst fn get_mobileCountryCode() -> i32;
            inst fn get_mobileNetworkCode() -> i32;
            inst fn get_navigation() -> crate::UnityEngine::Android::AndroidNavigation;
            inst fn get_navigationHidden() -> crate::UnityEngine::Android::AndroidNavigationHidden;
            inst fn get_orientation() -> crate::UnityEngine::Android::AndroidOrientation;
            inst fn get_primaryLocaleCountry() -> __il::Gc<__il::Il2CppString>;
            inst fn get_primaryLocaleLanguage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_screenHeightDp() -> i32;
            inst fn get_screenLayout() -> i32;
            inst fn get_screenLayoutDirection() -> crate::UnityEngine::Android::AndroidScreenLayoutDirection;
            inst fn get_screenLayoutLong() -> crate::UnityEngine::Android::AndroidScreenLayoutLong;
            inst fn get_screenLayoutRound() -> crate::UnityEngine::Android::AndroidScreenLayoutRound;
            inst fn get_screenLayoutSize() -> crate::UnityEngine::Android::AndroidScreenLayoutSize;
            inst fn get_screenWidthDp() -> i32;
            inst fn get_smallestScreenWidthDp() -> i32;
            inst fn get_touchScreen() -> crate::UnityEngine::Android::AndroidTouchScreen;
            inst fn get_uiMode() -> i32;
            inst fn get_uiModeNight() -> crate::UnityEngine::Android::AndroidUIModeNight;
            inst fn get_uiModeType() -> crate::UnityEngine::Android::AndroidUIModeType;
        }
    }
}
