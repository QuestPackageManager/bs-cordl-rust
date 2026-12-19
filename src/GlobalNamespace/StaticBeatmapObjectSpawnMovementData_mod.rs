#[cfg(feature = "cordl_class_StaticBeatmapObjectSpawnMovementData")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct StaticBeatmapObjectSpawnMovementData {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_StaticBeatmapObjectSpawnMovementData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::StaticBeatmapObjectSpawnMovementData
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "StaticBeatmapObjectSpawnMovementData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "StaticBeatmapObjectSpawnMovementData")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "StaticBeatmapObjectSpawnMovementData"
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
#[cfg(feature = "StaticBeatmapObjectSpawnMovementData")]
impl std::ops::Deref for crate::GlobalNamespace::StaticBeatmapObjectSpawnMovementData {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "StaticBeatmapObjectSpawnMovementData")]
impl std::ops::DerefMut for crate::GlobalNamespace::StaticBeatmapObjectSpawnMovementData {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "StaticBeatmapObjectSpawnMovementData")]
impl crate::GlobalNamespace::StaticBeatmapObjectSpawnMovementData {
    pub const kBaseLinesYPos: f32 = 0.25f32;
    pub const kNoteLinesDistance: f32 = 0.6f32;
    pub const kObstacleVerticalOffset: f32 = -0.15f32;
    pub fn Get2DNoteOffset(
        noteLineIndex: i32,
        noteLinesCount: i32,
        noteLineLayer: crate::GlobalNamespace::NoteLineLayer,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (i32, i32, crate::GlobalNamespace::NoteLineLayer),
                            (),
                            crate::UnityEngine::Vector2,
                            3usize,
                        >("Get2DNoteOffset")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Get2DNoteOffset", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Vector2 = unsafe {
            cordl_method_info
                .invoke_unchecked((), (noteLineIndex, noteLinesCount, noteLineLayer))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn LineYPosForLineLayer(
        lineLayer: crate::GlobalNamespace::NoteLineLayer,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::NoteLineLayer),
                            (),
                            f32,
                            1usize,
                        >("LineYPosForLineLayer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "LineYPosForLineLayer", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (lineLayer))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_StaticBeatmapObjectSpawnMovementData")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::StaticBeatmapObjectSpawnMovementData
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_StaticBeatmapObjectSpawnMovementData")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::StaticBeatmapObjectSpawnMovementData
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
