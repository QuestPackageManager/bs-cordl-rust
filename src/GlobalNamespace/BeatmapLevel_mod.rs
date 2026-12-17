#[cfg(feature = "cordl_class_BeatmapLevel")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BeatmapLevel {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub version: i32,
    pub hasPrecalculatedData: bool,
    pub levelID: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub songName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub songSubName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub songAuthorName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub allMappers: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        >,
    >,
    pub allLighters: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        >,
    >,
    pub beatsPerMinute: f32,
    pub integratedLufs: f32,
    pub songTimeOffset: f32,
    pub previewStartTime: f32,
    pub previewDuration: f32,
    pub songDuration: f32,
    pub contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
    pub previewMediaData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IPreviewMediaData>,
    pub _gameplayTypeBeatmapBasicDatas: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::Dictionary_2<
            crate::System::ValueTuple_3<
                crate::GlobalNamespace::GameplayType,
                crate::GlobalNamespace::BeatmapCharacteristic,
                crate::GlobalNamespace::BeatmapDifficulty,
            >,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
        >,
    >,
    pub _characteristicsCaches: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<
                quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>,
            >,
        >,
    >,
    pub _beatmapKeysCache: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::BeatmapKey>,
    >,
}
#[cfg(feature = "cordl_class_BeatmapLevel")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::BeatmapLevel {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BeatmapLevel";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "BeatmapLevel")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "BeatmapLevel"))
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
#[cfg(feature = "BeatmapLevel")]
impl std::ops::Deref for crate::GlobalNamespace::BeatmapLevel {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapLevel")]
impl std::ops::DerefMut for crate::GlobalNamespace::BeatmapLevel {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapLevel")]
impl crate::GlobalNamespace::BeatmapLevel {
    pub const kInvalidVersion: i32 = -1i32;
    pub fn AddBeatmapBasicData(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
        characteristic: crate::GlobalNamespace::BeatmapCharacteristic,
        difficulty: crate::GlobalNamespace::BeatmapDifficulty,
        beatmapBasicData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::GlobalNamespace::GameplayType,
                            crate::GlobalNamespace::BeatmapCharacteristic,
                            crate::GlobalNamespace::BeatmapDifficulty,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "AddBeatmapBasicData"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddBeatmapBasicData",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (gameplayType, characteristic, difficulty, beatmapBasicData),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CollectCharacteristics(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::GlobalNamespace::GameplayType),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::GlobalNamespace::BeatmapCharacteristic,
                                >,
                            >,
                            1usize,
                        >("CollectCharacteristics")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CollectCharacteristics", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (gameplayType))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetBeatmapKeys(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapKey>,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                crate::GlobalNamespace::BeatmapKey,
                            >,
                        >, 0usize>("GetBeatmapKeys")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetBeatmapKeys",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapKey>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetCharacteristics(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::GlobalNamespace::GameplayType),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::GlobalNamespace::BeatmapCharacteristic,
                                >,
                            >,
                            1usize,
                        >("GetCharacteristics")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCharacteristics", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (gameplayType))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetColorScheme(
        &mut self,
        beatmapKey: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapKey>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ColorScheme>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::GlobalNamespace::BeatmapKey,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::ColorScheme,
                            >,
                            1usize,
                        >("GetColorScheme")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetColorScheme", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ColorScheme> =
            unsafe { cordl_method_info.invoke_unchecked(self, (beatmapKey))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetDifficulties(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
        characteristic: crate::GlobalNamespace::BeatmapCharacteristic,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::GlobalNamespace::BeatmapDifficulty,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::GlobalNamespace::GameplayType,
                            crate::GlobalNamespace::BeatmapCharacteristic,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                crate::GlobalNamespace::BeatmapDifficulty,
                            >,
                        >, 2usize>("GetDifficulties")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetDifficulties",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::GlobalNamespace::BeatmapDifficulty,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (gameplayType, characteristic))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetDifficultyBeatmapData_ByRef0(
        &mut self,
        beatmapKey: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapKey>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::GlobalNamespace::BeatmapKey,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::BeatmapBasicData,
                            >,
                            1usize,
                        >("GetDifficultyBeatmapData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetDifficultyBeatmapData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData> =
            unsafe { cordl_method_info.invoke_unchecked(self, (beatmapKey))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetDifficultyBeatmapData_GameplayType_BeatmapCharacteristic_BeatmapDifficulty1(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
        characteristic: crate::GlobalNamespace::BeatmapCharacteristic,
        difficulty: crate::GlobalNamespace::BeatmapDifficulty,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                crate::GlobalNamespace::GameplayType,
                                crate::GlobalNamespace::BeatmapCharacteristic,
                                crate::GlobalNamespace::BeatmapDifficulty,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::BeatmapBasicData,
                            >,
                            3usize,
                        >("GetDifficultyBeatmapData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetDifficultyBeatmapData", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData> = unsafe {
            cordl_method_info.invoke_unchecked(self, (gameplayType, characteristic, difficulty))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetEnvironmentName_ByRef0(
        &mut self,
        beatmapKey: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::BeatmapKey>,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::EnvironmentName> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::GlobalNamespace::BeatmapKey,
                            >),
                            (),
                            crate::GlobalNamespace::EnvironmentName,
                            1usize,
                        >("GetEnvironmentName")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetEnvironmentName", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::EnvironmentName =
            unsafe { cordl_method_info.invoke_unchecked(self, (beatmapKey))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetEnvironmentName_GameplayType_BeatmapCharacteristic_BeatmapDifficulty1(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
        characteristic: crate::GlobalNamespace::BeatmapCharacteristic,
        difficulty: crate::GlobalNamespace::BeatmapDifficulty,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::EnvironmentName> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::GlobalNamespace::GameplayType,
                            crate::GlobalNamespace::BeatmapCharacteristic,
                            crate::GlobalNamespace::BeatmapDifficulty,
                        ), (), crate::GlobalNamespace::EnvironmentName, 3usize>(
                            "GetEnvironmentName",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetEnvironmentName",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::GlobalNamespace::EnvironmentName = unsafe {
            cordl_method_info.invoke_unchecked(self, (gameplayType, characteristic, difficulty))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn HasGameplayType(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(crate::GlobalNamespace::GameplayType), (), bool, 1usize>(
                            "HasGameplayType",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HasGameplayType",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked(self, (gameplayType))? };
        Ok(__cordl_ret.into())
    }
    pub fn InvalidateCaches(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "InvalidateCaches",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InvalidateCaches",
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
    pub fn New(
        version: i32,
        hasPrecalculatedData: bool,
        levelID: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        songName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        songSubName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        songAuthorName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        allMappers: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
        allLighters: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
        beatsPerMinute: f32,
        integratedLufs: f32,
        songTimeOffset: f32,
        previewStartTime: f32,
        previewDuration: f32,
        songDuration: f32,
        contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
        previewMediaData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IPreviewMediaData>,
        beatmapBasicData: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::Dictionary_2<
                crate::System::ValueTuple_3<
                    crate::GlobalNamespace::GameplayType,
                    crate::GlobalNamespace::BeatmapCharacteristic,
                    crate::GlobalNamespace::BeatmapDifficulty,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        i32,
                        bool,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<
                            quest_hook::libil2cpp::Il2CppArray<
                                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            >,
                        >,
                        quest_hook::libil2cpp::Gc<
                            quest_hook::libil2cpp::Il2CppArray<
                                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            >,
                        >,
                        f32,
                        f32,
                        f32,
                        f32,
                        f32,
                        f32,
                        crate::GlobalNamespace::PlayerSensitivityFlag,
                        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IPreviewMediaData>,
                        quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::Dictionary_2<
                                crate::System::ValueTuple_3<
                                    crate::GlobalNamespace::GameplayType,
                                    crate::GlobalNamespace::BeatmapCharacteristic,
                                    crate::GlobalNamespace::BeatmapDifficulty,
                                >,
                                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
                            >,
                        >,
                    ), (), (), 17usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(
                &mut *__cordl_object,
                (
                    version,
                    hasPrecalculatedData,
                    levelID,
                    songName,
                    songSubName,
                    songAuthorName,
                    allMappers,
                    allLighters,
                    beatsPerMinute,
                    integratedLufs,
                    songTimeOffset,
                    previewStartTime,
                    previewDuration,
                    songDuration,
                    contentRating,
                    previewMediaData,
                    beatmapBasicData,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn RemoveBeatmapBasicData(
        &mut self,
        gameplayType: crate::GlobalNamespace::GameplayType,
        characteristic: crate::GlobalNamespace::BeatmapCharacteristic,
        difficulty: crate::GlobalNamespace::BeatmapDifficulty,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::GlobalNamespace::GameplayType,
                            crate::GlobalNamespace::BeatmapCharacteristic,
                            crate::GlobalNamespace::BeatmapDifficulty,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "RemoveBeatmapBasicData"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RemoveBeatmapBasicData",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (gameplayType, characteristic, difficulty))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _GetBeatmapKeys_b__23_3(
        &mut self,
        entry: crate::System::ValueTuple_3<
            crate::GlobalNamespace::GameplayType,
            crate::GlobalNamespace::BeatmapCharacteristic,
            crate::GlobalNamespace::BeatmapDifficulty,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::BeatmapKey> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(crate::System::ValueTuple_3<
                            crate::GlobalNamespace::GameplayType,
                            crate::GlobalNamespace::BeatmapCharacteristic,
                            crate::GlobalNamespace::BeatmapDifficulty,
                        >), (), crate::GlobalNamespace::BeatmapKey, 1usize>(
                            "<GetBeatmapKeys>b__23_3",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "<GetBeatmapKeys>b__23_3",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::GlobalNamespace::BeatmapKey =
            unsafe { cordl_method_info.invoke_unchecked(self, (entry))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        version: i32,
        hasPrecalculatedData: bool,
        levelID: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        songName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        songSubName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        songAuthorName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        allMappers: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
        allLighters: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
        beatsPerMinute: f32,
        integratedLufs: f32,
        songTimeOffset: f32,
        previewStartTime: f32,
        previewDuration: f32,
        songDuration: f32,
        contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
        previewMediaData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IPreviewMediaData>,
        beatmapBasicData: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::Dictionary_2<
                crate::System::ValueTuple_3<
                    crate::GlobalNamespace::GameplayType,
                    crate::GlobalNamespace::BeatmapCharacteristic,
                    crate::GlobalNamespace::BeatmapDifficulty,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            i32,
                            bool,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                                >,
                            >,
                            f32,
                            f32,
                            f32,
                            f32,
                            f32,
                            f32,
                            crate::GlobalNamespace::PlayerSensitivityFlag,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IPreviewMediaData>,
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::Dictionary_2<
                                    crate::System::ValueTuple_3<
                                        crate::GlobalNamespace::GameplayType,
                                        crate::GlobalNamespace::BeatmapCharacteristic,
                                        crate::GlobalNamespace::BeatmapDifficulty,
                                    >,
                                    quest_hook::libil2cpp::Gc<
                                        crate::GlobalNamespace::BeatmapBasicData,
                                    >,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 17usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                17usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    version,
                    hasPrecalculatedData,
                    levelID,
                    songName,
                    songSubName,
                    songAuthorName,
                    allMappers,
                    allLighters,
                    beatsPerMinute,
                    integratedLufs,
                    songTimeOffset,
                    previewStartTime,
                    previewDuration,
                    songDuration,
                    contentRating,
                    previewMediaData,
                    beatmapBasicData,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_gameplayTypeBeatmapBasicData(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IReadOnlyDictionary_2<
                crate::System::ValueTuple_3<
                    crate::GlobalNamespace::GameplayType,
                    crate::GlobalNamespace::BeatmapCharacteristic,
                    crate::GlobalNamespace::BeatmapDifficulty,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IReadOnlyDictionary_2<
                                crate::System::ValueTuple_3<
                                    crate::GlobalNamespace::GameplayType,
                                    crate::GlobalNamespace::BeatmapCharacteristic,
                                    crate::GlobalNamespace::BeatmapDifficulty,
                                >,
                                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
                            >,
                        >, 0usize>("get_gameplayTypeBeatmapBasicData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_gameplayTypeBeatmapBasicData",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IReadOnlyDictionary_2<
                crate::System::ValueTuple_3<
                    crate::GlobalNamespace::GameplayType,
                    crate::GlobalNamespace::BeatmapCharacteristic,
                    crate::GlobalNamespace::BeatmapDifficulty,
                >,
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapBasicData>,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatmapLevel")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::BeatmapLevel {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatmapLevel")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::BeatmapLevel {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
