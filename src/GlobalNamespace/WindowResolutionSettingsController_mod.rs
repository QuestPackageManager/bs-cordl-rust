use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_WindowResolutionSettingsController")]
cordl_type! {
    #[il2cpp("", "WindowResolutionSettingsController", feature = "WindowResolutionSettingsController")]
    class WindowResolutionSettingsController: crate::GlobalNamespace::ListSettingsController, marker = UnityObject {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _windowResolutions: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Mathematics::int2>>,
        }
        methods {
            virtual(8) fn ApplyValue(idx: i32);
            virtual(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            ctor fn New();
            virtual(9) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
