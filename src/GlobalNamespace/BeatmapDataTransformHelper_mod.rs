#[cfg(feature = "cordl_class_BeatmapDataTransformHelper")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BeatmapDataTransformHelper {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_BeatmapDataTransformHelper")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::BeatmapDataTransformHelper {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BeatmapDataTransformHelper";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "BeatmapDataTransformHelper")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "BeatmapDataTransformHelper")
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
#[cfg(feature = "BeatmapDataTransformHelper")]
impl std::ops::Deref for crate::GlobalNamespace::BeatmapDataTransformHelper {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapDataTransformHelper")]
impl std::ops::DerefMut for crate::GlobalNamespace::BeatmapDataTransformHelper {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapDataTransformHelper")]
impl crate::GlobalNamespace::BeatmapDataTransformHelper {
    pub fn AddTestBurstSlider(
        _cordl_time: f32,
        beat: f32,
        duration: f32,
        headRotation: i32,
        headLineIndex: i32,
        headNoteLineLayer: crate::GlobalNamespace::NoteLineLayer,
        headCutDirection: crate::GlobalNamespace::NoteCutDirection,
        tailRotation: i32,
        tailLineIndex: i32,
        tailNoteLineLayer: crate::GlobalNamespace::NoteLineLayer,
        tailCutDirection: crate::GlobalNamespace::NoteCutDirection,
        sliceCount: i32,
        squishAmount: f32,
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            f32,
                            f32,
                            f32,
                            i32,
                            i32,
                            crate::GlobalNamespace::NoteLineLayer,
                            crate::GlobalNamespace::NoteCutDirection,
                            i32,
                            i32,
                            crate::GlobalNamespace::NoteLineLayer,
                            crate::GlobalNamespace::NoteCutDirection,
                            i32,
                            f32,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                        ), (), quest_hook::libil2cpp::Void, 14usize>(
                            "AddTestBurstSlider"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddTestBurstSlider",
                                14usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    _cordl_time,
                    beat,
                    duration,
                    headRotation,
                    headLineIndex,
                    headNoteLineLayer,
                    headCutDirection,
                    tailRotation,
                    tailLineIndex,
                    tailNoteLineLayer,
                    tailCutDirection,
                    sliceCount,
                    squishAmount,
                    beatmapData,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AddTestSlider(
        _cordl_time: f32,
        beat: f32,
        duration: f32,
        headRotation: i32,
        headLineIndex: i32,
        headNoteLineLayer: crate::GlobalNamespace::NoteLineLayer,
        headCutDirection: crate::GlobalNamespace::NoteCutDirection,
        headControlPointLength: f32,
        tailRotation: i32,
        tailLineIndex: i32,
        tailNoteLineLayer: crate::GlobalNamespace::NoteLineLayer,
        tailCutDirection: crate::GlobalNamespace::NoteCutDirection,
        tailControlPointLength: f32,
        hasHeadNote: bool,
        hasTailNote: bool,
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            f32,
                            f32,
                            f32,
                            i32,
                            i32,
                            crate::GlobalNamespace::NoteLineLayer,
                            crate::GlobalNamespace::NoteCutDirection,
                            f32,
                            i32,
                            i32,
                            crate::GlobalNamespace::NoteLineLayer,
                            crate::GlobalNamespace::NoteCutDirection,
                            f32,
                            bool,
                            bool,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapData>,
                        ), (), quest_hook::libil2cpp::Void, 16usize>(
                            "AddTestSlider"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddTestSlider",
                                16usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    _cordl_time,
                    beat,
                    duration,
                    headRotation,
                    headLineIndex,
                    headNoteLineLayer,
                    headCutDirection,
                    headControlPointLength,
                    tailRotation,
                    tailLineIndex,
                    tailNoteLineLayer,
                    tailCutDirection,
                    tailControlPointLength,
                    hasHeadNote,
                    hasTailNote,
                    beatmapData,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateTransformedBeatmapData(
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
        beatmapKey: crate::GlobalNamespace::BeatmapKey,
        beatmapLevel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevel>,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        originalEnvironmentInfo: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::EnvironmentInfoSO,
        >,
        screenDisplacementEffects: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IReadonlyBeatmapData,
                                >,
                                crate::GlobalNamespace::BeatmapKey,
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
                                    crate::GlobalNamespace::EnvironmentInfoSO,
                                >,
                                bool,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IReadonlyBeatmapData,
                            >,
                            7usize,
                        >("CreateTransformedBeatmapData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateTransformedBeatmapData", 7usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    beatmapData,
                    beatmapKey,
                    beatmapLevel,
                    gameplayModifiers,
                    playerSpecificSettings,
                    originalEnvironmentInfo,
                    screenDisplacementEffects,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateTransformedBeatmapDataAsync(
        beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
        beatmapKey: crate::GlobalNamespace::BeatmapKey,
        beatmapLevel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevel>,
        gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
        playerSpecificSettings: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::PlayerSpecificSettings,
        >,
        originalEnvironmentInfo: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::EnvironmentInfoSO,
        >,
        screenDisplacementEffects: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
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
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
                            crate::GlobalNamespace::BeatmapKey,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevel>,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::PlayerSpecificSettings,
                            >,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
                            bool,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::Threading::Tasks::Task_1<
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::IReadonlyBeatmapData,
                                >,
                            >,
                        >, 7usize>("CreateTransformedBeatmapDataAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateTransformedBeatmapDataAsync",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            >,
        > = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    beatmapData,
                    beatmapKey,
                    beatmapLevel,
                    gameplayModifiers,
                    playerSpecificSettings,
                    originalEnvironmentInfo,
                    screenDisplacementEffects,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn IsObstaclesMergingNeeded(
        beatmapLevelId: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        screenDisplacementEffectsEnabled: bool,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            bool,
                        ), (), bool, 2usize>("IsObstaclesMergingNeeded")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsObstaclesMergingNeeded",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe {
            cordl_method_info
                .invoke_unchecked((), (beatmapLevelId, screenDisplacementEffectsEnabled))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatmapDataTransformHelper")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::BeatmapDataTransformHelper
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatmapDataTransformHelper")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::BeatmapDataTransformHelper
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
