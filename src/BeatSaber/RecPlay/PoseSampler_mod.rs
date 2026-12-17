#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseSampler")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PoseSampler {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseSampler")]
unsafe impl quest_hook::libil2cpp::Type for crate::BeatSaber::RecPlay::PoseSampler {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.RecPlay";
    const CLASS_NAME: &'static str = "PoseSampler";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("BeatSaber.RecPlay", "PoseSampler")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "BeatSaber.RecPlay", "PoseSampler")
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
#[cfg(feature = "BeatSaber+RecPlay+PoseSampler")]
impl std::ops::Deref for crate::BeatSaber::RecPlay::PoseSampler {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+RecPlay+PoseSampler")]
impl std::ops::DerefMut for crate::BeatSaber::RecPlay::PoseSampler {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+RecPlay+PoseSampler")]
impl crate::BeatSaber::RecPlay::PoseSampler {
    pub fn FindPoseSample(
        frames: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>,
        >,
        _cordl_time: f32,
        nearest: i32,
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::RecPlay::FrameSample> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::BeatSaber::RecPlay::PoseFrame,
                                >,
                            >,
                            f32,
                            i32,
                        ), (), crate::BeatSaber::RecPlay::FrameSample, 3usize>(
                            "FindPoseSample"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FindPoseSample",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::BeatSaber::RecPlay::FrameSample =
            unsafe { cordl_method_info.invoke_unchecked((), (frames, _cordl_time, nearest))? };
        Ok(__cordl_ret.into())
    }
    pub fn InterpolatePoseSample(
        frames: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>,
        >,
        sample: quest_hook::libil2cpp::ByRef<crate::BeatSaber::RecPlay::FrameSample>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Pose> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::BeatSaber::RecPlay::PoseFrame,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<crate::BeatSaber::RecPlay::FrameSample>,
                        ), (), crate::UnityEngine::Pose, 2usize>(
                            "InterpolatePoseSample"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InterpolatePoseSample",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Pose =
            unsafe { cordl_method_info.invoke_unchecked((), (frames, sample))? };
        Ok(__cordl_ret.into())
    }
    pub fn SamplePose(
        frames: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>,
        >,
        _cordl_time: f32,
        nearest: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Pose> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::BeatSaber::RecPlay::PoseFrame,
                                >,
                            >,
                            f32,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                        ), (), crate::UnityEngine::Pose, 3usize>(
                            "SamplePose"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SamplePose",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Pose =
            unsafe { cordl_method_info.invoke_unchecked((), (frames, _cordl_time, nearest))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseSampler")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::BeatSaber::RecPlay::PoseSampler {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseSampler")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::BeatSaber::RecPlay::PoseSampler {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
