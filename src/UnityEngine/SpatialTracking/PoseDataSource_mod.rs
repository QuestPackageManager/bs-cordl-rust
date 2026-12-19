#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+PoseDataSource")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PoseDataSource {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+PoseDataSource")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::SpatialTracking::PoseDataSource {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.SpatialTracking";
    const CLASS_NAME: &'static str = "PoseDataSource";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.SpatialTracking",
                "PoseDataSource",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.SpatialTracking", "PoseDataSource"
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
#[cfg(feature = "UnityEngine+SpatialTracking+PoseDataSource")]
impl std::ops::Deref for crate::UnityEngine::SpatialTracking::PoseDataSource {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+SpatialTracking+PoseDataSource")]
impl std::ops::DerefMut for crate::UnityEngine::SpatialTracking::PoseDataSource {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+SpatialTracking+PoseDataSource")]
impl crate::UnityEngine::SpatialTracking::PoseDataSource {
    pub fn GetDataFromSource(
        poseSource: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose,
        resultPose: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Pose>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::SpatialTracking::PoseDataFlags> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Pose>,
                        ), (), crate::UnityEngine::SpatialTracking::PoseDataFlags, 2usize>(
                            "GetDataFromSource",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetDataFromSource",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::SpatialTracking::PoseDataFlags =
            unsafe { cordl_method_info.invoke_unchecked((), (poseSource, resultPose))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetNodePoseData(
        node: crate::UnityEngine::XR::XRNode,
        resultPose: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Pose>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::SpatialTracking::PoseDataFlags> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::XR::XRNode,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Pose>,
                        ), (), crate::UnityEngine::SpatialTracking::PoseDataFlags, 2usize>(
                            "GetNodePoseData",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetNodePoseData",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::SpatialTracking::PoseDataFlags =
            unsafe { cordl_method_info.invoke_unchecked((), (node, resultPose))? };
        Ok(__cordl_ret.into())
    }
    pub fn TryGetDataFromSource(
        poseSource: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose,
        resultPose: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Pose>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Pose>,
                        ), (), bool, 2usize>("TryGetDataFromSource")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TryGetDataFromSource",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (poseSource, resultPose))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+PoseDataSource")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::SpatialTracking::PoseDataSource
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+PoseDataSource")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::SpatialTracking::PoseDataSource
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
