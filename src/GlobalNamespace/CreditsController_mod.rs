use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreditsController")]
cordl_type! {
    #[il2cpp("", "CreditsController", feature = "CreditsController")]
    class CreditsController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioPlayer: __il::Gc<crate::GlobalNamespace::AudioPlayerBase>,
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _contentRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _overflowHeight: f32,
            pub _contentWrapper: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _beforeMusicPacksCredits: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _afterMusicPacksCredits: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>,
            pub _creditsSceneSetupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _didFinish: bool,
            pub _isPaused: bool,
        }
        methods {
            inst fn Finish();
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn PauseCredits();
            inst fn ScrollCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn SpawnAllCredits(musicPackCredits: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn SpawnCredits(creditsToSpawn: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>, initialHeight: f32) -> f32;
            inst fn Start();
            inst fn StartAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UnpauseCredits();
            inst fn _ctor() = ".ctor";
        }
    }
}
