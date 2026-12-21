use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+SceneNames")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "SceneNames", feature = "BeatSaber+Destinations+SceneNames")]
    class SceneNames: __il::Il2CppObject {
        consts {
            kBigMirrorEnvironmentSceneName: &'static str = "BigMirrorEnvironment";
            kCreditsSceneName: &'static str = "Credits";
            kGameCoreSceneName: &'static str = "GameCore";
            kGameInitSceneName: &'static str = "GameInit";
            kGameLoaderSceneName: &'static str = "GameLoader";
            kHealthWarningSceneName: &'static str = "HealthWarning";
            kMainMenuSceneName: &'static str = "MainMenu";
            kMissionGameplaySceneName: &'static str = "MissionGameplay";
            kMultiplayerEnvironmentSceneName: &'static str = "MultiplayerEnvironment";
            kMultiplayerGameplaySceneName: &'static str = "MultiplayerGameplay";
            kShaderWarmUpSceneName: &'static str = "ShaderWarmup";
            kStandardGameplaySceneName: &'static str = "StandardGameplay";
            kStartupErrorSceneName: &'static str = "StartupError";
            kTheFirstEnvironmentSceneName: &'static str = "DefaultEnvironment";
            kTutorialEnvironmentSceneName: &'static str = "TutorialEnvironment";
            kTutorialSceneName: &'static str = "Tutorial";
        }
        methods {
            static fn ShouldDisableRootObjects(sceneName: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
