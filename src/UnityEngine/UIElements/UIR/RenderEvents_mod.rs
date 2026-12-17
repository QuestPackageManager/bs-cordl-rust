#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderEvents")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct RenderEvents {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderEvents")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::UIElements::UIR::RenderEvents {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements.UIR";
    const CLASS_NAME: &'static str = "RenderEvents";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.UIElements.UIR", "RenderEvents")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.UIElements.UIR", "RenderEvents"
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
#[cfg(feature = "UnityEngine+UIElements+UIR+RenderEvents")]
impl std::ops::Deref for crate::UnityEngine::UIElements::UIR::RenderEvents {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UIR+RenderEvents")]
impl std::ops::DerefMut for crate::UnityEngine::UIElements::UIR::RenderEvents {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UIR+RenderEvents")]
impl crate::UnityEngine::UIElements::UIR::RenderEvents {
    pub fn DepthFirstOnChildAdded(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        parent: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
        index: i32,
    ) -> quest_hook::libil2cpp::Result<u32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >,
                            i32,
                        ), (), u32, 4usize>("DepthFirstOnChildAdded")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DepthFirstOnChildAdded",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u32 = unsafe {
            cordl_method_info.invoke_unchecked((), (renderTreeManager, parent, ve, index))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DepthFirstOnClippingChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        parentRenderData: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderData,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        hierarchical: bool,
        isRootOfChange: bool,
        isPendingHierarchicalRepaint: bool,
        inheritedClipRectIDChanged: bool,
        inheritedMaskingChanged: bool,
        device: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            bool,
                            bool,
                            bool,
                            bool,
                            bool,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::UIRenderDevice,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 11usize>(
                            "DepthFirstOnClippingChanged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DepthFirstOnClippingChanged",
                                11usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    renderTreeManager,
                    parentRenderData,
                    renderData,
                    dirtyID,
                    hierarchical,
                    isRootOfChange,
                    isPendingHierarchicalRepaint,
                    inheritedClipRectIDChanged,
                    inheritedMaskingChanged,
                    device,
                    stats,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DepthFirstOnElementRemoving(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<u32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >,
                        ), (), u32, 2usize>("DepthFirstOnElementRemoving")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DepthFirstOnElementRemoving",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u32 =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn DepthFirstOnOpacityChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        parentCompositeOpacity: f32,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        hierarchical: bool,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
        isDoingFullVertexRegeneration: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            f32,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                            bool,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(
                            "DepthFirstOnOpacityChanged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DepthFirstOnOpacityChanged",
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
                    renderTreeManager,
                    parentCompositeOpacity,
                    renderData,
                    dirtyID,
                    hierarchical,
                    stats,
                    isDoingFullVertexRegeneration,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DepthFirstOnTransformOrSizeChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        device: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>,
        isAncestorOfChangeSkinned: bool,
        transformChanged: bool,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::UIRenderDevice,
                            >,
                            bool,
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(
                            "DepthFirstOnTransformOrSizeChanged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DepthFirstOnTransformOrSizeChanged",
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
                    renderTreeManager,
                    renderData,
                    dirtyID,
                    device,
                    isAncestorOfChangeSkinned,
                    transformChanged,
                    stats,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DepthFirstRemoveRenderData(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "DepthFirstRemoveRenderData"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DepthFirstRemoveRenderData",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn DetermineSelfClipMethod(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::UIR::ClipMethod> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                        ), (), crate::UnityEngine::UIElements::UIR::ClipMethod, 2usize>(
                            "DetermineSelfClipMethod",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DetermineSelfClipMethod",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::UIR::ClipMethod =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn DisconnectRenderTreeFromParent(
        parentTree: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
        nestedTree: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTree,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTree,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "DisconnectRenderTreeFromParent",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DisconnectRenderTreeFromParent",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (parentTree, nestedTree))? };
        Ok(__cordl_ret.into())
    }
    pub fn DisconnectSubTree(
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >), (), quest_hook::libil2cpp::Void, 1usize>(
                                "DisconnectSubTree"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "DisconnectSubTree",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn DoDepthFirstRemoveRenderData(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "DoDepthFirstRemoveRenderData"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DoDepthFirstRemoveRenderData",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetClipRectIDClipInfo(
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector4> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >), (), crate::UnityEngine::Vector4, 1usize>(
                                "GetClipRectIDClipInfo"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "GetClipRectIDClipInfo",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::Vector4 =
            unsafe { cordl_method_info.invoke_unchecked((), (renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetTransformIDTransformInfo(
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Matrix4x4> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >), (), crate::UnityEngine::Matrix4x4, 1usize>(
                                "GetTransformIDTransformInfo",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "GetTransformIDTransformInfo",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::Matrix4x4 =
            unsafe { cordl_method_info.invoke_unchecked((), (renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn InitColorIDs(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >,
                        ), (), bool, 2usize>("InitColorIDs")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InitColorIDs",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn NeedsColorID(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >), (), bool, 1usize>("NeedsColorID")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "NeedsColorID",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn NeedsTextCoreSettings(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >), (), bool, 1usize>(
                                "NeedsTextCoreSettings"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "NeedsTextCoreSettings",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn NeedsTransformID(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >), (), bool, 1usize>("NeedsTransformID")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "NeedsTransformID",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn NudgeVerticesToNewSpace(
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        device: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::UIRenderDevice,
                            >,
                        ), (), bool, 3usize>("NudgeVerticesToNewSpace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "NudgeVerticesToNewSpace",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe {
            cordl_method_info.invoke_unchecked((), (renderData, renderTreeManager, device))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn OnColorChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "OnColorChanged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "OnColorChanged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (renderTreeManager, renderData, dirtyID, stats))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PrepareNudgeVertices(
        device: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>,
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>,
        src: quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
        dst: quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
        count: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::UIRenderDevice,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::MeshHandle,
                            >,
                            quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
                            quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "PrepareNudgeVertices"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PrepareNudgeVertices",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (device, mesh, src, dst, count))? };
        Ok(__cordl_ret.into())
    }
    pub fn ProcessOnClippingChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "ProcessOnClippingChanged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ProcessOnClippingChanged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (renderTreeManager, renderData, dirtyID, stats))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ProcessOnColorChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "ProcessOnColorChanged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ProcessOnColorChanged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (renderTreeManager, renderData, dirtyID, stats))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ProcessOnOpacityChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "ProcessOnOpacityChanged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ProcessOnOpacityChanged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (renderTreeManager, renderData, dirtyID, stats))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ProcessOnTransformOrSizeChanged(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
        dirtyID: u32,
        stats: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "ProcessOnTransformOrSizeChanged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ProcessOnTransformOrSizeChanged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (renderTreeManager, renderData, dirtyID, stats))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ResetRenderData(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "ResetRenderData"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ResetRenderData",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetColorValues(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "SetColorValues"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetColorValues",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn UpdateLocalFlipsWinding(
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >), (), bool, 1usize>(
                                "UpdateLocalFlipsWinding"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "UpdateLocalFlipsWinding",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (renderData))? };
        Ok(__cordl_ret.into())
    }
    pub fn UpdateTextCoreSettings(
        renderTreeManager: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::UIElements::UIR::RenderTreeManager,
        >,
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderTreeManager,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >,
                        ), (), bool, 2usize>("UpdateTextCoreSettings")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "UpdateTextCoreSettings",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (renderTreeManager, ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn UpdateZeroScaling(
        renderData: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::UIR::RenderData,
                            >), (), quest_hook::libil2cpp::Void, 1usize>(
                                "UpdateZeroScaling"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "UpdateZeroScaling",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (renderData))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderEvents")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::UIR::RenderEvents
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderEvents")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::UIR::RenderEvents
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
