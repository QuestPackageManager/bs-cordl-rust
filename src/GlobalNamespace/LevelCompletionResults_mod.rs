#[cfg(feature = "cordl_class_LevelCompletionResults")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LevelCompletionResults {
    __cordl_parent: crate::GlobalNamespace::LevelCompletionResultsBase,
    pub gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
    pub leftSaberMovementDistance: f32,
    pub rightSaberMovementDistance: f32,
    pub leftHandMovementDistance: f32,
    pub rightHandMovementDistance: f32,
    pub notGoodCount: i32,
    pub okCount: i32,
    pub maxCutScore: i32,
    pub totalCutScore: i32,
    pub goodCutsCountForNotesWithFullScoreScoringType: i32,
    pub averageCenterDistanceCutScoreForNotesWithFullScoreScoringType: f32,
    pub averageCutScoreForNotesWithFullScoreScoringType: f32,
    pub invalidated: bool,
}
#[cfg(feature = "cordl_class_LevelCompletionResults")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::LevelCompletionResults {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LevelCompletionResults";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "LevelCompletionResults")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "LevelCompletionResults"))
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
#[cfg(feature = "LevelCompletionResults")]
impl std::ops::Deref for crate::GlobalNamespace::LevelCompletionResults {
    type Target = crate::GlobalNamespace::LevelCompletionResultsBase;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl std::ops::DerefMut for crate::GlobalNamespace::LevelCompletionResults {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl crate::GlobalNamespace::LevelCompletionResults {
    pub fn CompareTo(
        &mut self,
        obj: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >),
                            (),
                            i32,
                            1usize,
                        >("CompareTo")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CompareTo", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, (obj))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateFromSerializedData(
        reader: quest_hook::libil2cpp::Gc<crate::LiteNetLib::Utils::NetDataReader>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::LiteNetLib::Utils::NetDataReader,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::LevelCompletionResults,
                            >,
                            1usize,
                        >("CreateFromSerializedData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateFromSerializedData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults> =
            unsafe { cordl_method_info.invoke_unchecked((), (reader))? };
        Ok(__cordl_ret.into())
    }
    pub fn LiteNetLib_Utils_INetImmutableSerializable_LevelCompletionResults__CreateFromSerializedData(
        &mut self,
        reader: quest_hook::libil2cpp::Gc<crate::LiteNetLib::Utils::NetDataReader>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::LiteNetLib::Utils::NetDataReader,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::LevelCompletionResults,
                            >,
                            1usize,
                        >(
                            "LiteNetLib.Utils.INetImmutableSerializable<LevelCompletionResults>.CreateFromSerializedData",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "LiteNetLib.Utils.INetImmutableSerializable<LevelCompletionResults>.CreateFromSerializedData",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults> =
            unsafe { cordl_method_info.invoke_unchecked(self, (reader))? };
        Ok(__cordl_ret.into())
    }
    pub fn New_0() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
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
    pub fn New_GameplayModifiers_LevelScore_RankModel_Rank__cordl_bool_f32_f32_f32_f32_LevelCompletionResultsBase_LevelEndStateType_LevelCompletionResultsBase_LevelEndAction_f32_i32_i32_i32_i32_i32_i32_i32_i32_f32_f32_i32_f32__cordl_bool_f32_1(
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        score: crate::GlobalNamespace::LevelScore,
        rank: crate::GlobalNamespace::RankModel_Rank,
        fullCombo: bool,
        leftSaberMovementDistance: f32,
        rightSaberMovementDistance: f32,
        leftHandMovementDistance: f32,
        rightHandMovementDistance: f32,
        levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
        levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
        energy: f32,
        goodCutsCount: i32,
        badCutsCount: i32,
        missedCutsCount: i32,
        notGoodCount: i32,
        okCount: i32,
        maxCutScore: i32,
        totalCutScore: i32,
        goodCutsCountForNotesWithFullScoreScoringType: i32,
        averageCenterDistanceCutScoreForNotesWithFullScoreScoringType: f32,
        averageCutScoreForNotesWithFullScoreScoringType: f32,
        maxCombo: i32,
        endSongTime: f32,
        invalidated: bool,
        startSongTime: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
                        crate::GlobalNamespace::LevelScore,
                        crate::GlobalNamespace::RankModel_Rank,
                        bool,
                        f32,
                        f32,
                        f32,
                        f32,
                        crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
                        crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
                        f32,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                        f32,
                        f32,
                        i32,
                        f32,
                        bool,
                        f32,
                    ), (), (), 25usize>(".ctor")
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
                    gameplayModifiers,
                    score,
                    rank,
                    fullCombo,
                    leftSaberMovementDistance,
                    rightSaberMovementDistance,
                    leftHandMovementDistance,
                    rightHandMovementDistance,
                    levelEndStateType,
                    levelEndAction,
                    energy,
                    goodCutsCount,
                    badCutsCount,
                    missedCutsCount,
                    notGoodCount,
                    okCount,
                    maxCutScore,
                    totalCutScore,
                    goodCutsCountForNotesWithFullScoreScoringType,
                    averageCenterDistanceCutScoreForNotesWithFullScoreScoringType,
                    averageCutScoreForNotesWithFullScoreScoringType,
                    maxCombo,
                    endSongTime,
                    invalidated,
                    startSongTime,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn Serialize(
        &mut self,
        writer: quest_hook::libil2cpp::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::LiteNetLib::Utils::NetDataWriter,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("Serialize")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Serialize", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (writer))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_0(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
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
    pub fn _ctor_GameplayModifiers_LevelScore_RankModel_Rank__cordl_bool_f32_f32_f32_f32_LevelCompletionResultsBase_LevelEndStateType_LevelCompletionResultsBase_LevelEndAction_f32_i32_i32_i32_i32_i32_i32_i32_i32_f32_f32_i32_f32__cordl_bool_f32_1(
        &mut self,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        score: crate::GlobalNamespace::LevelScore,
        rank: crate::GlobalNamespace::RankModel_Rank,
        fullCombo: bool,
        leftSaberMovementDistance: f32,
        rightSaberMovementDistance: f32,
        leftHandMovementDistance: f32,
        rightHandMovementDistance: f32,
        levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
        levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
        energy: f32,
        goodCutsCount: i32,
        badCutsCount: i32,
        missedCutsCount: i32,
        notGoodCount: i32,
        okCount: i32,
        maxCutScore: i32,
        totalCutScore: i32,
        goodCutsCountForNotesWithFullScoreScoringType: i32,
        averageCenterDistanceCutScoreForNotesWithFullScoreScoringType: f32,
        averageCutScoreForNotesWithFullScoreScoringType: f32,
        maxCombo: i32,
        endSongTime: f32,
        invalidated: bool,
        startSongTime: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
                            crate::GlobalNamespace::LevelScore,
                            crate::GlobalNamespace::RankModel_Rank,
                            bool,
                            f32,
                            f32,
                            f32,
                            f32,
                            crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
                            crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
                            f32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            f32,
                            f32,
                            i32,
                            f32,
                            bool,
                            f32,
                        ), (), quest_hook::libil2cpp::Void, 25usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                25usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    gameplayModifiers,
                    score,
                    rank,
                    fullCombo,
                    leftSaberMovementDistance,
                    rightSaberMovementDistance,
                    leftHandMovementDistance,
                    rightHandMovementDistance,
                    levelEndStateType,
                    levelEndAction,
                    energy,
                    goodCutsCount,
                    badCutsCount,
                    missedCutsCount,
                    notGoodCount,
                    okCount,
                    maxCutScore,
                    totalCutScore,
                    goodCutsCountForNotesWithFullScoreScoringType,
                    averageCenterDistanceCutScoreForNotesWithFullScoreScoringType,
                    averageCutScoreForNotesWithFullScoreScoringType,
                    maxCombo,
                    endSongTime,
                    invalidated,
                    startSongTime,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_cumulativeScore(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), i32, 0usize>("get_cumulativeScore")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_cumulativeScore",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResults")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::LevelCompletionResults {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResults")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::LevelCompletionResults {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl AsRef<crate::LiteNetLib::Utils::INetImmutableSerializable>
    for crate::GlobalNamespace::LevelCompletionResults
{
    fn as_ref(&self) -> &crate::LiteNetLib::Utils::INetImmutableSerializable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl AsMut<crate::LiteNetLib::Utils::INetImmutableSerializable>
    for crate::GlobalNamespace::LevelCompletionResults
{
    fn as_mut(&mut self) -> &mut crate::LiteNetLib::Utils::INetImmutableSerializable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl
    AsRef<
        crate::LiteNetLib::Utils::INetImmutableSerializable_1<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
        >,
    > for crate::GlobalNamespace::LevelCompletionResults
{
    fn as_ref(
        &self,
    ) -> &crate::LiteNetLib::Utils::INetImmutableSerializable_1<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl
    AsMut<
        crate::LiteNetLib::Utils::INetImmutableSerializable_1<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
        >,
    > for crate::GlobalNamespace::LevelCompletionResults
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::LiteNetLib::Utils::INetImmutableSerializable_1<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl AsRef<crate::System::IComparable> for crate::GlobalNamespace::LevelCompletionResults {
    fn as_ref(&self) -> &crate::System::IComparable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "LevelCompletionResults")]
impl AsMut<crate::System::IComparable> for crate::GlobalNamespace::LevelCompletionResults {
    fn as_mut(&mut self) -> &mut crate::System::IComparable {
        unsafe { std::mem::transmute(self) }
    }
}
