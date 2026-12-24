use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HealthWarningViewController")]
cordl_type! {
    #[il2cpp("", "HealthWarningViewController", feature = "HealthWarningViewController")]
    class HealthWarningViewController: crate::GlobalNamespace::CompletableViewController, marker = UnityObject {
        fields {
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _safeAreaRectChecker: __il::Gc<crate::GlobalNamespace::SafeAreaRectChecker>,
            pub _duration: f32,
            pub _healthAndSafetyTextMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _healthAndSafetyLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _requiresInteraction: bool,
            pub _dismissCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn DismissHealthAndSafety() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Init(requiresInteraction: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
