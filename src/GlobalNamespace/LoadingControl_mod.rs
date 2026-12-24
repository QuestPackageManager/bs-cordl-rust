use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LoadingControl")]
cordl_type! {
    #[il2cpp("", "LoadingControl", feature = "LoadingControl")]
    class LoadingControl: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _loadingContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _loadingText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _refreshText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _refreshButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _refreshContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _downloadingContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _downloadingText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _donwloadingProgressImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub didPressRefreshButtonEvent: __il::Gc<crate::System::Action>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            inst fn Awake();
            inst fn Hide();
            ctor fn New();
            inst fn OnDestroy();
            inst fn ShowDownloadingProgress(text: __il::Gc<__il::Il2CppString>, downloadingProgress: f32);
            inst fn ShowLoading(text: __il::Gc<__il::Il2CppString>);
            inst fn ShowText(text: __il::Gc<__il::Il2CppString>, showRefreshButton: bool);
            inst fn _Awake_b__14_0() = "<Awake>b__14_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didPressRefreshButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_isLoading() -> bool;
            inst fn remove_didPressRefreshButtonEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
