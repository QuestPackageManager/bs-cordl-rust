#[cfg(feature = "cordl_class_MenuTransitionsHelper")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct MenuTransitionsHelper {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _appInitScenesTransitionSetupData:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::AppInitScenesTransitionSetupData>,
    pub _standardLevelScenesTransitionSetupData:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
    pub _multiplayerLevelScenesTransitionSetupData: quest_hook::libil2cpp::Gc<
        crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
    >,
    pub _missionLevelScenesTransitionSetupData:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
    pub _tutorialScenesTransitionSetupData:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>,
    pub _creditsScenesTransitionSetupData:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>,
    pub _gameScenesManager: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameScenesManager>,
    pub _beatmapDataLoader: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
    pub _beatmapLevelsEntitlementModel:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
    pub _audioClipAsyncLoader:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
    pub _settingsManager: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::SettingsManager>,
    pub _telemetryModel: quest_hook::libil2cpp::Gc<crate::Analytics::Model::TelemetryModel>,
    pub _beatmapLevelsModel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
    pub _gameplayEventsDispatcher:
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
    pub _standardLevelFinishedCallback: quest_hook::libil2cpp::Gc<
        crate::System::Action_2<
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
            >,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
        >,
    >,
    pub _standardLevelRestartedCallback: quest_hook::libil2cpp::Gc<
        crate::System::Action_2<
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
            >,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
        >,
    >,
    pub _multiplayerLevelFinishedCallback: quest_hook::libil2cpp::Gc<
        crate::System::Action_2<
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
            >,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MultiplayerResultsData>,
        >,
    >,
    pub _multiplayerDidDisconnectCallback: quest_hook::libil2cpp::Gc<
        crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>,
    >,
    pub _missionLevelFinishedCallback: quest_hook::libil2cpp::Gc<
        crate::System::Action_2<
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
            >,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MissionCompletionResults>,
        >,
    >,
    pub _missionLevelRestartedCallback: quest_hook::libil2cpp::Gc<
        crate::System::Action_2<
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
            >,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MissionCompletionResults>,
        >,
    >,
}
#[cfg(feature = "cordl_class_MenuTransitionsHelper")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::MenuTransitionsHelper {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "MenuTransitionsHelper";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "MenuTransitionsHelper")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "MenuTransitionsHelper"))
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "MenuTransitionsHelper")]
impl std::ops::Deref for crate::GlobalNamespace::MenuTransitionsHelper {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "MenuTransitionsHelper")]
impl std::ops::DerefMut for crate::GlobalNamespace::MenuTransitionsHelper {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "MenuTransitionsHelper")]
impl crate::GlobalNamespace::MenuTransitionsHelper {
    pub fn Dispose(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Dispose")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Dispose",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn HandleCreditsSceneDidFinish(
        &mut self,
        creditsSceneTransitionSetupData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::CreditsScenesTransitionSetupData,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::CreditsScenesTransitionSetupData,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "HandleCreditsSceneDidFinish"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HandleCreditsSceneDidFinish",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (creditsSceneTransitionSetupData))? };
        Ok(__cordl_ret.into())
    }
    pub fn HandleMainGameSceneDidFinish(
        &mut self,
        standardLevelScenesTransitionSetupData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
        >,
        levelCompletionResults: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::LevelCompletionResults,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::LevelCompletionResults,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "HandleMainGameSceneDidFinish"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HandleMainGameSceneDidFinish",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    standardLevelScenesTransitionSetupData,
                    levelCompletionResults,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn HandleMissionLevelSceneDidFinish(
        &mut self,
        missionLevelScenesTransitionSetupData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
        >,
        missionCompletionResults: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::MissionCompletionResults,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::MissionCompletionResults,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "HandleMissionLevelSceneDidFinish",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HandleMissionLevelSceneDidFinish",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    missionLevelScenesTransitionSetupData,
                    missionCompletionResults,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn HandleMultiplayerLevelDidDisconnect(
        &mut self,
        multiplayerLevelScenesTransitionSetupData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
        >,
        disconnectedReason: crate::GlobalNamespace::DisconnectedReason,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
                            >,
                            crate::GlobalNamespace::DisconnectedReason,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "HandleMultiplayerLevelDidDisconnect",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HandleMultiplayerLevelDidDisconnect",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    multiplayerLevelScenesTransitionSetupData,
                    disconnectedReason,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn HandleMultiplayerLevelDidFinish(
        &mut self,
        multiplayerLevelScenesTransitionSetupData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
        >,
        multiplayerResultsData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::MultiplayerResultsData,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::MultiplayerResultsData,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "HandleMultiplayerLevelDidFinish",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HandleMultiplayerLevelDidFinish",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    multiplayerLevelScenesTransitionSetupData,
                    multiplayerResultsData,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn HandleTutorialSceneDidFinish(
        &mut self,
        tutorialSceneTransitionSetupData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::TutorialScenesTransitionSetupData,
        >,
        endState: crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::TutorialScenesTransitionSetupData,
                                >,
                                crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("HandleTutorialSceneDidFinish")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "HandleTutorialSceneDidFinish", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (tutorialSceneTransitionSetupData, endState))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn IsStandardLevelSceneOnTop(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("IsStandardLevelSceneOnTop")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsStandardLevelSceneOnTop",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn RestartGame(
        &mut self,
        finishCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::System::Action_1<
                                quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>,
                            >,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "RestartGame"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RestartGame",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (finishCallback))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetProcessCulture(
        culture: quest_hook::libil2cpp::Gc<crate::System::Globalization::CultureInfo>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Globalization::CultureInfo,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("SetProcessCulture")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SetProcessCulture", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (culture))? };
        Ok(__cordl_ret.into())
    }
    pub fn ShowCredits(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("ShowCredits")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ShowCredits",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn StartBeatmapEditor(
        &mut self,
        beatmapEditorFinishedCallback: quest_hook::libil2cpp::Gc<crate::System::Action>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<crate::System::Action>),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("StartBeatmapEditor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "StartBeatmapEditor", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (beatmapEditorFinishedCallback))? };
        Ok(__cordl_ret.into())
    }
    pub fn StartBeatmapEditorStandardLevel(
        &mut self,
        beatmapLevelData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatmapLevelData>,
        beatmapKey: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapKey>,
        beatmapLevel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevel>,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        practiceSettings: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PracticeSettings>,
        colorScheme: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ColorScheme>,
        environmentsListModel: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::EnvironmentsListModel,
        >,
        data: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapEditorStartTestLevelData>,
        beforeSceneSwitchCallback: quest_hook::libil2cpp::Gc<crate::System::Action>,
        afterSceneSwitchCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>>,
        >,
        levelFinishedCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_2<
                quest_hook::libil2cpp::Gc<
                    crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupData,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IBeatmapLevelData,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::GlobalNamespace::BeatmapKey,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::BeatmapLevel,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::GameplayModifiers,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PlayerSpecificSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PracticeSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::ColorScheme,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::EnvironmentsListModel,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::GlobalNamespace::BeatmapEditorStartTestLevelData,
                                >,
                                quest_hook::libil2cpp::Gc<crate::System::Action>,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_1<
                                        quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_2<
                                        quest_hook::libil2cpp::Gc<
                                            crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupData,
                                        >,
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::LevelCompletionResults,
                                        >,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            12usize,
                        >("StartBeatmapEditorStandardLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "StartBeatmapEditorStandardLevel", 12usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    beatmapLevelData,
                    beatmapKey,
                    beatmapLevel,
                    gameplayModifiers,
                    playerSpecificSettings,
                    practiceSettings,
                    colorScheme,
                    environmentsListModel,
                    data,
                    beforeSceneSwitchCallback,
                    afterSceneSwitchCallback,
                    levelFinishedCallback,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn StartMissionLevel(
        &mut self,
        missionId: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        beatmapKey: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapKey>,
        beatmapLevel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevel>,
        playerOverrideColorScheme: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ColorScheme>,
        playerOverrideLightshowColors: bool,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        missionObjectives: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MissionObjective>,
            >,
        >,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        environmentsListModel: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::EnvironmentsListModel,
        >,
        beforeSceneSwitchCallback: quest_hook::libil2cpp::Gc<crate::System::Action>,
        levelFinishedCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_2<
                quest_hook::libil2cpp::Gc<
                    crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MissionCompletionResults>,
            >,
        >,
        levelRestartedCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_2<
                quest_hook::libil2cpp::Gc<
                    crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MissionCompletionResults>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::GlobalNamespace::BeatmapKey,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::BeatmapLevel,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::ColorScheme,
                                >,
                                bool,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::GameplayModifiers,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppArray<
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::MissionObjective,
                                        >,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PlayerSpecificSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::EnvironmentsListModel,
                                >,
                                quest_hook::libil2cpp::Gc<crate::System::Action>,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_2<
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
                                        >,
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::MissionCompletionResults,
                                        >,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_2<
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::MissionLevelScenesTransitionSetupData,
                                        >,
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::MissionCompletionResults,
                                        >,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            12usize,
                        >("StartMissionLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "StartMissionLevel", 12usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    missionId,
                    beatmapKey,
                    beatmapLevel,
                    playerOverrideColorScheme,
                    playerOverrideLightshowColors,
                    gameplayModifiers,
                    missionObjectives,
                    playerSpecificSettings,
                    environmentsListModel,
                    beforeSceneSwitchCallback,
                    levelFinishedCallback,
                    levelRestartedCallback,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn StartMultiplayerLevel(
        &mut self,
        gameMode: crate::GlobalNamespace::GameMode,
        beatmapKey: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapKey>,
        beatmapLevel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevel>,
        beatmapLevelData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatmapLevelData>,
        overrideColorScheme: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ColorScheme>,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        environmentsListModel: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::EnvironmentsListModel,
        >,
        practiceSettings: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PracticeSettings>,
        backButtonText: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        useTestNoteCutSoundEffects: bool,
        beforeSceneSwitchCallback: quest_hook::libil2cpp::Gc<crate::System::Action>,
        levelFinishedCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_2<
                quest_hook::libil2cpp::Gc<
                    crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MultiplayerResultsData>,
            >,
        >,
        didDisconnectCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                crate::GlobalNamespace::GameMode,
                                quest_hook::libil2cpp::ByRef<
                                    crate::GlobalNamespace::BeatmapKey,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::BeatmapLevel,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IBeatmapLevelData,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::ColorScheme,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::GameplayModifiers,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PlayerSpecificSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::EnvironmentsListModel,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PracticeSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                bool,
                                quest_hook::libil2cpp::Gc<crate::System::Action>,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_2<
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData,
                                        >,
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::MultiplayerResultsData,
                                        >,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_1<
                                        crate::GlobalNamespace::DisconnectedReason,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            14usize,
                        >("StartMultiplayerLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "StartMultiplayerLevel", 14usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    gameMode,
                    beatmapKey,
                    beatmapLevel,
                    beatmapLevelData,
                    overrideColorScheme,
                    gameplayModifiers,
                    playerSpecificSettings,
                    environmentsListModel,
                    practiceSettings,
                    backButtonText,
                    useTestNoteCutSoundEffects,
                    beforeSceneSwitchCallback,
                    levelFinishedCallback,
                    didDisconnectCallback,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn StartStandardLevel(
        &mut self,
        gameMode: crate::GlobalNamespace::GameMode,
        beatmapKey: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapKey>,
        beatmapLevel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevel>,
        overrideEnvironmentSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::OverrideEnvironmentSettings,
        >,
        playerOverrideColorScheme: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ColorScheme>,
        playerOverrideLightshowColors: bool,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        practiceSettings: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PracticeSettings>,
        environmentsListModel: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::EnvironmentsListModel,
        >,
        gameplayAdditionalInformation: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::GameplayAdditionalInformation,
        >,
        beforeSceneSwitchToGameplayCallback: quest_hook::libil2cpp::Gc<crate::System::Action>,
        afterSceneSwitchToGameplayCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>>,
        >,
        levelFinishedCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_2<
                quest_hook::libil2cpp::Gc<
                    crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
            >,
        >,
        levelRestartedCallback: quest_hook::libil2cpp::Gc<
            crate::System::Action_2<
                quest_hook::libil2cpp::Gc<
                    crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
            >,
        >,
        beatmapLevelData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatmapLevelData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                crate::GlobalNamespace::GameMode,
                                quest_hook::libil2cpp::ByRef<
                                    crate::GlobalNamespace::BeatmapKey,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::BeatmapLevel,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::OverrideEnvironmentSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::ColorScheme,
                                >,
                                bool,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::GameplayModifiers,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PlayerSpecificSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PracticeSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::EnvironmentsListModel,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::GameplayAdditionalInformation,
                                >,
                                quest_hook::libil2cpp::Gc<crate::System::Action>,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_1<
                                        quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_2<
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
                                        >,
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::LevelCompletionResults,
                                        >,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Action_2<
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::StandardLevelScenesTransitionSetupData,
                                        >,
                                        quest_hook::libil2cpp::Gc<
                                            crate::GlobalNamespace::LevelCompletionResults,
                                        >,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IBeatmapLevelData,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            16usize,
                        >("StartStandardLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "StartStandardLevel", 16usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    gameMode,
                    beatmapKey,
                    beatmapLevel,
                    overrideEnvironmentSettings,
                    playerOverrideColorScheme,
                    playerOverrideLightshowColors,
                    gameplayModifiers,
                    playerSpecificSettings,
                    practiceSettings,
                    environmentsListModel,
                    gameplayAdditionalInformation,
                    beforeSceneSwitchToGameplayCallback,
                    afterSceneSwitchToGameplayCallback,
                    levelFinishedCallback,
                    levelRestartedCallback,
                    beatmapLevelData,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn StartTutorial(
        &mut self,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        beforeSceneSwitchCallback: quest_hook::libil2cpp::Gc<crate::System::Action>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::PlayerSpecificSettings,
                            >,
                            quest_hook::libil2cpp::Gc<crate::System::Action>,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "StartTutorial"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "StartTutorial",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (playerSpecificSettings, beforeSceneSwitchCallback))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn TryStopStandardLevel(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("TryStopStandardLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TryStopStandardLevel",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_MenuTransitionsHelper")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::MenuTransitionsHelper {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_MenuTransitionsHelper")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::MenuTransitionsHelper {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "MenuTransitionsHelper")]
impl AsRef<crate::System::IDisposable> for crate::GlobalNamespace::MenuTransitionsHelper {
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "MenuTransitionsHelper")]
impl AsMut<crate::System::IDisposable> for crate::GlobalNamespace::MenuTransitionsHelper {
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
