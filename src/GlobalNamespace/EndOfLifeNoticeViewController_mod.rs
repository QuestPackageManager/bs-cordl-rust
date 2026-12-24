use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EndOfLifeNoticeViewController")]
cordl_type! {
    #[il2cpp("", "EndOfLifeNoticeViewController", feature = "EndOfLifeNoticeViewController")]
    class EndOfLifeNoticeViewController: crate::GlobalNamespace::CompletableViewController, marker = UnityObject {
        fields {
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _duration: f32,
            pub _endOfLifeNoticeTextMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _endOfLifeNoticeLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _enableOkButtonCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn EnableOkButton() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
