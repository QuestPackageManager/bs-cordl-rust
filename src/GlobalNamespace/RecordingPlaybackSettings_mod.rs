#[cfg(feature = "cordl_class_RecordingPlaybackSettings")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct RecordingPlaybackSettings {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub headPositionOffset: crate::UnityEngine::Vector3,
    pub headRotationOffset: crate::UnityEngine::Vector3,
    pub headSmoothing: f32,
    pub controllersSmoothing: f32,
    pub controllersTimeOffsetSec: f32,
    pub cameraFov: f32,
}
#[cfg(feature = "cordl_class_RecordingPlaybackSettings")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::RecordingPlaybackSettings {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "RecordingPlaybackSettings";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "RecordingPlaybackSettings")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "RecordingPlaybackSettings"))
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
#[cfg(feature = "RecordingPlaybackSettings")]
impl std::ops::Deref for crate::GlobalNamespace::RecordingPlaybackSettings {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "RecordingPlaybackSettings")]
impl std::ops::DerefMut for crate::GlobalNamespace::RecordingPlaybackSettings {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "RecordingPlaybackSettings")]
impl crate::GlobalNamespace::RecordingPlaybackSettings {
    pub fn New(
        headPositionOffset: crate::UnityEngine::Vector3,
        headRotationOffset: crate::UnityEngine::Vector3,
        headSmoothing: f32,
        controllersSmoothing: f32,
        controllersTimeOffsetSec: f32,
        cameraFov: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        crate::UnityEngine::Vector3,
                        crate::UnityEngine::Vector3,
                        f32,
                        f32,
                        f32,
                        f32,
                    ), (), (), 6usize>(".ctor")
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
                    headPositionOffset,
                    headRotationOffset,
                    headSmoothing,
                    controllersSmoothing,
                    controllersTimeOffsetSec,
                    cameraFov,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        headPositionOffset: crate::UnityEngine::Vector3,
        headRotationOffset: crate::UnityEngine::Vector3,
        headSmoothing: f32,
        controllersSmoothing: f32,
        controllersTimeOffsetSec: f32,
        cameraFov: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::UnityEngine::Vector3,
                            crate::UnityEngine::Vector3,
                            f32,
                            f32,
                            f32,
                            f32,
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
                    headPositionOffset,
                    headRotationOffset,
                    headSmoothing,
                    controllersSmoothing,
                    controllersTimeOffsetSec,
                    cameraFov,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_RecordingPlaybackSettings")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::RecordingPlaybackSettings
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_RecordingPlaybackSettings")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::RecordingPlaybackSettings
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
