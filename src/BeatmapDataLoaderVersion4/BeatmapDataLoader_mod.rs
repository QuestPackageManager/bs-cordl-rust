#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BeatmapDataLoader")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BeatmapDataLoader {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BeatmapDataLoader")]
unsafe impl quest_hook::libil2cpp::Type for crate::BeatmapDataLoaderVersion4::BeatmapDataLoader {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatmapDataLoaderVersion4";
    const CLASS_NAME: &'static str = "BeatmapDataLoader";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatmapDataLoaderVersion4",
                "BeatmapDataLoader",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatmapDataLoaderVersion4", "BeatmapDataLoader"
                )
            })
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
#[cfg(feature = "BeatmapDataLoaderVersion4+BeatmapDataLoader")]
impl std::ops::Deref for crate::BeatmapDataLoaderVersion4::BeatmapDataLoader {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapDataLoaderVersion4+BeatmapDataLoader")]
impl std::ops::DerefMut for crate::BeatmapDataLoaderVersion4::BeatmapDataLoader {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapDataLoaderVersion4+BeatmapDataLoader")]
impl crate::BeatmapDataLoaderVersion4::BeatmapDataLoader {
    pub fn ConvertBasicEvents(
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
        lightshowSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapSaveDataVersion4::LightshowSaveData,
        >,
        bpmTimeProcessor: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
        environmentKeywords: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentKeywords>,
        lightEventConverter: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                            quest_hook::libil2cpp::Gc<
                                crate::BeatmapSaveDataVersion4::LightshowSaveData,
                            >,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentKeywords>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IBeatmapLightEventConverter,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "ConvertBasicEvents"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBasicEvents",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    beatmapData,
                    lightshowSaveData,
                    bpmTimeProcessor,
                    environmentKeywords,
                    lightEventConverter,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBeatmapObjects(
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
        beatmapSaveData: quest_hook::libil2cpp::Gc<crate::BeatmapSaveDataVersion4::BeatmapSaveData>,
        lightshowSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapSaveDataVersion4::LightshowSaveData,
        >,
        bpmTimeProcessor: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                            quest_hook::libil2cpp::Gc<
                                crate::BeatmapSaveDataVersion4::BeatmapSaveData,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::BeatmapSaveDataVersion4::LightshowSaveData,
                            >,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "ConvertBeatmapObjects"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBeatmapObjects",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    beatmapData,
                    beatmapSaveData,
                    lightshowSaveData,
                    bpmTimeProcessor,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertEventBoxGroups(
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
        lightshowSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapSaveDataVersion4::LightshowSaveData,
        >,
        bpmTimeProcessor: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
        environmentLightGroups: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IEnvironmentLightGroups,
        >,
        lightEventConverter: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        >,
        ignoreColorEvents: bool,
        ignoreRotationLoopCount: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                            quest_hook::libil2cpp::Gc<
                                crate::BeatmapSaveDataVersion4::LightshowSaveData,
                            >,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IEnvironmentLightGroups,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IBeatmapLightEventConverter,
                            >,
                            bool,
                            bool,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(
                            "ConvertEventBoxGroups"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertEventBoxGroups",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    beatmapData,
                    lightshowSaveData,
                    bpmTimeProcessor,
                    environmentLightGroups,
                    lightEventConverter,
                    ignoreColorEvents,
                    ignoreRotationLoopCount,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetBeatmapDataBasicInfoFromSaveDataJson(
        beatmapDataJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::BeatmapDataBasicInfo,
                            >,
                            1usize,
                        >("GetBeatmapDataBasicInfoFromSaveDataJson")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetBeatmapDataBasicInfoFromSaveDataJson", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo> =
            unsafe { cordl_method_info.invoke_unchecked((), (beatmapDataJson))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetBeatmapDataBasicInfoFromSaveDataJsonAsync(
        beatmapJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Threading::Tasks::Task_1<
                                    quest_hook::libil2cpp::Gc<
                                        crate::GlobalNamespace::BeatmapDataBasicInfo,
                                    >,
                                >,
                            >,
                            1usize,
                        >("GetBeatmapDataBasicInfoFromSaveDataJsonAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetBeatmapDataBasicInfoFromSaveDataJsonAsync", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (beatmapJson))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetBeatmapDataFromSaveData(
        audioSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapLevelSaveDataVersion4::AudioSaveData,
        >,
        beatmapSaveData: quest_hook::libil2cpp::Gc<crate::BeatmapSaveDataVersion4::BeatmapSaveData>,
        lightshowSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapSaveDataVersion4::LightshowSaveData,
        >,
        defaultLightshowSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapSaveDataVersion4::LightshowSaveData,
        >,
        beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
        loadingForDesignatedEnvironment: bool,
        targetEnvironmentInfo: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEnvironmentInfo>,
        environmentKeywords: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentKeywords>,
        environmentLightGroups: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IEnvironmentLightGroups,
        >,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        lightEventConverter: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::BeatmapLevelSaveDataVersion4::AudioSaveData,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::BeatmapSaveDataVersion4::BeatmapSaveData,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::BeatmapSaveDataVersion4::LightshowSaveData,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::BeatmapSaveDataVersion4::LightshowSaveData,
                                >,
                                crate::GlobalNamespace::BeatmapDifficulty,
                                bool,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IEnvironmentInfo,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::EnvironmentKeywords,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IEnvironmentLightGroups,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::GameplayModifiers,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PlayerSpecificSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IBeatmapLightEventConverter,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::BeatmapData,
                            >,
                            12usize,
                        >("GetBeatmapDataFromSaveData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetBeatmapDataFromSaveData", 12usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    audioSaveData,
                    beatmapSaveData,
                    lightshowSaveData,
                    defaultLightshowSaveData,
                    beatmapDifficulty,
                    loadingForDesignatedEnvironment,
                    targetEnvironmentInfo,
                    environmentKeywords,
                    environmentLightGroups,
                    gameplayModifiers,
                    playerSpecificSettings,
                    lightEventConverter,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetBeatmapDataFromSaveDataJson(
        audioDataJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        beatmapJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        lightshowJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        defaultLightshowJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
        loadingForDesignatedEnvironment: bool,
        targetEnvironmentInfo: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEnvironmentInfo>,
        originalEnvironmentInfo: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IEnvironmentInfo,
        >,
        beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        lightEventConverter: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                crate::GlobalNamespace::BeatmapDifficulty,
                                bool,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IEnvironmentInfo,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IEnvironmentInfo,
                                >,
                                crate::GlobalNamespace::BeatmapLevelDataVersion,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::GameplayModifiers,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::PlayerSpecificSettings,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IBeatmapLightEventConverter,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::BeatmapData,
                            >,
                            12usize,
                        >("GetBeatmapDataFromSaveDataJson")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetBeatmapDataFromSaveDataJson", 12usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    audioDataJson,
                    beatmapJson,
                    lightshowJson,
                    defaultLightshowJson,
                    beatmapDifficulty,
                    loadingForDesignatedEnvironment,
                    targetEnvironmentInfo,
                    originalEnvironmentInfo,
                    beatmapLevelDataVersion,
                    gameplayModifiers,
                    playerSpecificSettings,
                    lightEventConverter,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetBeatmapDataFromSaveDataJsonAsync(
        audioDataJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        beatmapJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        lightshowJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        defaultLightshowJson: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
        loadingForDesignatedEnvironment: bool,
        targetEnvironmentInfo: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEnvironmentInfo>,
        originalEnvironmentInfo: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IEnvironmentInfo,
        >,
        beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        lightEventConverter: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            crate::GlobalNamespace::BeatmapDifficulty,
                            bool,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEnvironmentInfo>,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEnvironmentInfo>,
                            crate::GlobalNamespace::BeatmapLevelDataVersion,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::PlayerSpecificSettings,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IBeatmapLightEventConverter,
                            >,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::Threading::Tasks::Task_1<
                                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                            >,
                        >, 12usize>("GetBeatmapDataFromSaveDataJsonAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetBeatmapDataFromSaveDataJsonAsync",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
            >,
        > = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    audioDataJson,
                    beatmapJson,
                    lightshowJson,
                    defaultLightshowJson,
                    beatmapDifficulty,
                    loadingForDesignatedEnvironment,
                    targetEnvironmentInfo,
                    originalEnvironmentInfo,
                    beatmapLevelDataVersion,
                    gameplayModifiers,
                    playerSpecificSettings,
                    lightEventConverter,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn InsertFallbackLighting(
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
        defaultLightshowSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapSaveDataVersion4::LightshowSaveData,
        >,
        bpmTimeProcessor: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
        environmentKeywords: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentKeywords>,
        environmentLightGroups: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IEnvironmentLightGroups,
        >,
        lightEventConverter: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                            quest_hook::libil2cpp::Gc<
                                crate::BeatmapSaveDataVersion4::LightshowSaveData,
                            >,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentKeywords>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IEnvironmentLightGroups,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IBeatmapLightEventConverter,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "InsertFallbackLighting"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InsertFallbackLighting",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    beatmapData,
                    defaultLightshowSaveData,
                    bpmTimeProcessor,
                    environmentKeywords,
                    environmentLightGroups,
                    lightEventConverter,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn LoadLightshow(
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
        lightshowSaveData: quest_hook::libil2cpp::Gc<
            crate::BeatmapSaveDataVersion4::LightshowSaveData,
        >,
        bpmTimeProcessor: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
        environmentKeywords: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentKeywords>,
        environmentLightGroups: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IEnvironmentLightGroups,
        >,
        lightEventConverter: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        >,
        ignoreColorEvents: bool,
        ignoreRotationLoopCount: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                            quest_hook::libil2cpp::Gc<
                                crate::BeatmapSaveDataVersion4::LightshowSaveData,
                            >,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BpmTimeProcessor>,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentKeywords>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IEnvironmentLightGroups,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IBeatmapLightEventConverter,
                            >,
                            bool,
                            bool,
                        ), (), quest_hook::libil2cpp::Void, 8usize>(
                            "LoadLightshow"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "LoadLightshow",
                                8usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    beatmapData,
                    lightshowSaveData,
                    bpmTimeProcessor,
                    environmentKeywords,
                    environmentLightGroups,
                    lightEventConverter,
                    ignoreColorEvents,
                    ignoreRotationLoopCount,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BeatmapDataLoader")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatmapDataLoaderVersion4::BeatmapDataLoader
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BeatmapDataLoader")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatmapDataLoaderVersion4::BeatmapDataLoader
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
