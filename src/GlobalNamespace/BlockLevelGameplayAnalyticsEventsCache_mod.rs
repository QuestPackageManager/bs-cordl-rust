#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BlockLevelGameplayAnalyticsEventsCache {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _goodCuts: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::List_1<
            crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData,
        >,
    >,
    pub _badCuts: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::List_1<
            crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData,
        >,
    >,
    pub _missedBlocks: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::List_1<
            crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData,
        >,
    >,
    pub _bombHits: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::List_1<
            crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData,
        >,
    >,
    pub _obstacleHits: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::List_1<
            crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData,
        >,
    >,
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BlockLevelGameplayAnalyticsEventsCache";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "BlockLevelGameplayAnalyticsEventsCache")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "BlockLevelGameplayAnalyticsEventsCache"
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
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache")]
impl std::ops::Deref for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache")]
impl std::ops::DerefMut for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache")]
impl crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache {
    pub const kDefaultBlocksCacheCapacity: i32 = 512i32;
    pub const kDefaultBombsCacheCapacity: i32 = 20i32;
    pub const kDefaultObstaclesCacheCapacity: i32 = 50i32;
    #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
    pub type BadHitBlockData =
        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData;
    #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
    pub type BombHitData =
        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData;
    #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
    pub type GoodHitBlockData =
        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData;
    #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
    pub type MissedBlockData =
        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData;
    #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
    pub type ObstacleHitData =
        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData;
    pub fn AddBadCut(
        &mut self,
        beat: f32,
        failReason: crate::GlobalNamespace::NoteCutInfo_FailReason,
        colorType: crate::GlobalNamespace::ColorType,
        gameplayType: crate::GlobalNamespace::NoteData_GameplayType,
        lineIndex: crate::System::Nullable_1<i32>,
        lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            f32,
                            crate::GlobalNamespace::NoteCutInfo_FailReason,
                            crate::GlobalNamespace::ColorType,
                            crate::GlobalNamespace::NoteData_GameplayType,
                            crate::System::Nullable_1<i32>,
                            crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "AddBadCut"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddBadCut",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    beat,
                    failReason,
                    colorType,
                    gameplayType,
                    lineIndex,
                    lineLayer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AddBlockMiss(
        &mut self,
        beat: f32,
        colorType: crate::GlobalNamespace::ColorType,
        gameplayType: crate::GlobalNamespace::NoteData_GameplayType,
        lineIndex: crate::System::Nullable_1<i32>,
        lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            f32,
                            crate::GlobalNamespace::ColorType,
                            crate::GlobalNamespace::NoteData_GameplayType,
                            crate::System::Nullable_1<i32>,
                            crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "AddBlockMiss"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddBlockMiss",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (beat, colorType, gameplayType, lineIndex, lineLayer))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AddBombCut(
        &mut self,
        beat: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(f32), (), quest_hook::libil2cpp::Void, 1usize>("AddBombCut")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddBombCut",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (beat))? };
        Ok(__cordl_ret.into())
    }
    pub fn AddGoodCut(
        &mut self,
        beat: f32,
        score: f32,
        colorType: crate::GlobalNamespace::ColorType,
        gameplayType: crate::GlobalNamespace::NoteData_GameplayType,
        lineIndex: crate::System::Nullable_1<i32>,
        lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            f32,
                            f32,
                            crate::GlobalNamespace::ColorType,
                            crate::GlobalNamespace::NoteData_GameplayType,
                            crate::System::Nullable_1<i32>,
                            crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "AddGoodCut"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddGoodCut",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (beat, score, colorType, gameplayType, lineIndex, lineLayer),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AddObstacleHit(
        &mut self,
        beat: f32,
        duration: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(f32, f32), (), quest_hook::libil2cpp::Void, 2usize>(
                            "AddObstacleHit",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddObstacleHit",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (beat, duration))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsEmpty(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("IsEmpty")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsEmpty",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        maxBlocks: i32,
        maxBombs: i32,
        maxObstacles: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(i32, i32, i32), (), (), 3usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor
                .invoke_unchecked(&mut *__cordl_object, (maxBlocks, maxBombs, maxObstacles))?
        };
        Ok(__cordl_object.into())
    }
    pub fn SerializeJSON(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >,
                            0usize,
                        >("SerializeJSON")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SerializeJSON", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn WriteBadHitBlocksArray(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonTextWriter>,
        blocks: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData,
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
                                    crate::Newtonsoft::Json::JsonTextWriter,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("WriteBadHitBlocksArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteBadHitBlocksArray", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter, blocks))? };
        Ok(__cordl_ret.into())
    }
    pub fn WriteBombsHitArray(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonTextWriter>,
        bombHits: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData,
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
                                    crate::Newtonsoft::Json::JsonTextWriter,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("WriteBombsHitArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteBombsHitArray", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter, bombHits))? };
        Ok(__cordl_ret.into())
    }
    pub fn WriteCommonBlockFieldsToJson(
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonWriter>,
        beat: f32,
        colorType: u8,
        gameplayType: u8,
        lineIndex: crate::System::Nullable_1<u8>,
        lineLayer: crate::System::Nullable_1<u8>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonWriter>,
                            f32,
                            u8,
                            u8,
                            crate::System::Nullable_1<u8>,
                            crate::System::Nullable_1<u8>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "WriteCommonBlockFieldsToJson"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "WriteCommonBlockFieldsToJson",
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
                    jsonWriter,
                    beat,
                    colorType,
                    gameplayType,
                    lineIndex,
                    lineLayer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn WriteGoodCutsArray(
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonTextWriter>,
        blocks: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::Newtonsoft::Json::JsonTextWriter,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("WriteGoodCutsArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteGoodCutsArray", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (jsonWriter, blocks))? };
        Ok(__cordl_ret.into())
    }
    pub fn WriteMissedBlocksArray(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonTextWriter>,
        missedBlocks: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData,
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
                                    crate::Newtonsoft::Json::JsonTextWriter,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("WriteMissedBlocksArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteMissedBlocksArray", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter, missedBlocks))? };
        Ok(__cordl_ret.into())
    }
    pub fn WriteObstaclesHitArray(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonTextWriter>,
        obstacleHits: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData,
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
                                    crate::Newtonsoft::Json::JsonTextWriter,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("WriteObstaclesHitArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteObstaclesHitArray", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter, obstacleHits))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        maxBlocks: i32,
        maxBombs: i32,
        maxObstacles: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(i32, i32, i32), (), quest_hook::libil2cpp::Void, 3usize>(
                            ".ctor",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (maxBlocks, maxBombs, maxObstacles))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache")]
impl AsRef<crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache>
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache
{
    fn as_ref(&self) -> &crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache")]
impl AsMut<crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache>
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache
{
    fn as_mut(&mut self) -> &mut crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData {
    pub Beat: f32,
    pub FailReason: u8,
    pub ColorType: u8,
    pub GameplayType: u8,
    pub LineIndex: crate::System::Nullable_1<u8>,
    pub LineLayer: crate::System::Nullable_1<u8>,
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BlockLevelGameplayAnalyticsEventsCache/BadHitBlockData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "BlockLevelGameplayAnalyticsEventsCache/BadHitBlockData",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "BlockLevelGameplayAnalyticsEventsCache/BadHitBlockData"
                )
            })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
impl crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData {
    pub fn WriteFieldsToJson(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonWriter>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::JsonWriter,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("WriteFieldsToJson")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteFieldsToJson", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        beat: f32,
        failReason: u8,
        colorType: u8,
        gameplayType: u8,
        lineIndex: crate::System::Nullable_1<u8>,
        lineLayer: crate::System::Nullable_1<u8>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            f32,
                            u8,
                            u8,
                            u8,
                            crate::System::Nullable_1<u8>,
                            crate::System::Nullable_1<u8>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    beat,
                    failReason,
                    colorType,
                    gameplayType,
                    lineIndex,
                    lineLayer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct BlockLevelGameplayAnalyticsEventsCache_BombHitData {
    pub Beat: f32,
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BlockLevelGameplayAnalyticsEventsCache/BombHitData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "BlockLevelGameplayAnalyticsEventsCache/BombHitData",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "BlockLevelGameplayAnalyticsEventsCache/BombHitData"
                )
            })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
impl crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData {
    pub fn WriteFieldsToJson(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonWriter>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::JsonWriter,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("WriteFieldsToJson")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteFieldsToJson", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        beat: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(f32), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (beat))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData {
    pub Beat: f32,
    pub Score: f32,
    pub ColorType: u8,
    pub GameplayType: u8,
    pub LineIndex: crate::System::Nullable_1<u8>,
    pub LineLayer: crate::System::Nullable_1<u8>,
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BlockLevelGameplayAnalyticsEventsCache/GoodHitBlockData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "BlockLevelGameplayAnalyticsEventsCache/GoodHitBlockData",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "BlockLevelGameplayAnalyticsEventsCache/GoodHitBlockData"
                )
            })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
impl crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData {
    pub fn WriteFieldsToJson(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonWriter>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::JsonWriter,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("WriteFieldsToJson")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteFieldsToJson", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        beat: f32,
        score: f32,
        colorType: u8,
        gameplayType: u8,
        lineIndex: crate::System::Nullable_1<u8>,
        lineLayer: crate::System::Nullable_1<u8>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            f32,
                            f32,
                            u8,
                            u8,
                            crate::System::Nullable_1<u8>,
                            crate::System::Nullable_1<u8>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (beat, score, colorType, gameplayType, lineIndex, lineLayer),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct BlockLevelGameplayAnalyticsEventsCache_MissedBlockData {
    pub Beat: f32,
    pub ColorType: u8,
    pub GameplayType: u8,
    pub LineIndex: crate::System::Nullable_1<u8>,
    pub LineLayer: crate::System::Nullable_1<u8>,
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BlockLevelGameplayAnalyticsEventsCache/MissedBlockData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "BlockLevelGameplayAnalyticsEventsCache/MissedBlockData",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "BlockLevelGameplayAnalyticsEventsCache/MissedBlockData"
                )
            })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
impl crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData {
    pub fn WriteFieldsToJson(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonWriter>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::JsonWriter,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("WriteFieldsToJson")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteFieldsToJson", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        beat: f32,
        colorType: u8,
        gameplayType: u8,
        lineIndex: crate::System::Nullable_1<u8>,
        lineLayer: crate::System::Nullable_1<u8>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            f32,
                            u8,
                            u8,
                            crate::System::Nullable_1<u8>,
                            crate::System::Nullable_1<u8>,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (beat, colorType, gameplayType, lineIndex, lineLayer))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData {
    pub Beat: f32,
    pub Duration: f32,
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BlockLevelGameplayAnalyticsEventsCache/ObstacleHitData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "BlockLevelGameplayAnalyticsEventsCache/ObstacleHitData",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "BlockLevelGameplayAnalyticsEventsCache/ObstacleHitData"
                )
            })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
impl crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData {
    pub fn WriteFieldsToJson(
        &mut self,
        jsonWriter: quest_hook::libil2cpp::Gc<crate::Newtonsoft::Json::JsonWriter>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::Newtonsoft::Json::JsonWriter,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("WriteFieldsToJson")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WriteFieldsToJson", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (jsonWriter))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        beat: f32,
        duration: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(f32, f32), (), quest_hook::libil2cpp::Void, 2usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (beat, duration))? };
        Ok(__cordl_ret.into())
    }
}
