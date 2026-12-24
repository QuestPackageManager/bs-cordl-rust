use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IEnvironmentInfo")]
cordl_type! {
    #[il2cpp("", "IEnvironmentInfo", feature = "IEnvironmentInfo")]
    interface IEnvironmentInfo, contract = IEnvironmentInfo_Methods {
        methods {
            virtual(2) fn get_defaultLightshowAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            virtual(1) fn get_environmentKeywords() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
            virtual(0) fn get_environmentLightGroups() -> __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>;
        }
    }
}
