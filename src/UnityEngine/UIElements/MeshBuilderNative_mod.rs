#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct MeshBuilderNative {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::UIElements::MeshBuilderNative {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "MeshBuilderNative";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.UIElements", "MeshBuilderNative")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.UIElements", "MeshBuilderNative"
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
#[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative")]
impl std::ops::Deref for crate::UnityEngine::UIElements::MeshBuilderNative {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative")]
impl std::ops::DerefMut for crate::UnityEngine::UIElements::MeshBuilderNative {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative")]
impl crate::UnityEngine::UIElements::MeshBuilderNative {
    #[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
    pub type NativeBorderParams =
        crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams;
    #[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
    pub type NativeColorPage = crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage;
    #[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
    pub type NativeRectParams = crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams;
    pub fn MakeBorder(
        borderParams: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::MeshWriteDataInterface> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams,
                        >), (), crate::UnityEngine::UIElements::MeshWriteDataInterface, 1usize>(
                            "MakeBorder",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeBorder",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::MeshWriteDataInterface =
            unsafe { cordl_method_info.invoke_unchecked((), (borderParams))? };
        Ok(__cordl_ret.into())
    }
    pub fn MakeBorder_Injected(
        borderParams: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams,
        >,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshWriteDataInterface,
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
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::UIElements::MeshWriteDataInterface,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("MakeBorder_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "MakeBorder_Injected", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (borderParams, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn MakeSolidRect(
        rectParams: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::MeshWriteDataInterface> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
                        >), (), crate::UnityEngine::UIElements::MeshWriteDataInterface, 1usize>(
                            "MakeSolidRect",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeSolidRect",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::MeshWriteDataInterface =
            unsafe { cordl_method_info.invoke_unchecked((), (rectParams))? };
        Ok(__cordl_ret.into())
    }
    pub fn MakeSolidRect_Injected(
        rectParams: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
        >,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshWriteDataInterface,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::MeshWriteDataInterface,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "MakeSolidRect_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeSolidRect_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (rectParams, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn MakeTexturedRect(
        rectParams: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::MeshWriteDataInterface> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
                        >), (), crate::UnityEngine::UIElements::MeshWriteDataInterface, 1usize>(
                            "MakeTexturedRect",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeTexturedRect",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::MeshWriteDataInterface =
            unsafe { cordl_method_info.invoke_unchecked((), (rectParams))? };
        Ok(__cordl_ret.into())
    }
    pub fn MakeTexturedRect_Injected(
        rectParams: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
        >,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshWriteDataInterface,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::MeshWriteDataInterface,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "MakeTexturedRect_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeTexturedRect_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (rectParams, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn MakeVectorGraphics9SliceBackground(
        svgVertices: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::UIElements::Vertex>,
        >,
        svgIndices: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u16>>,
        svgWidth: f32,
        svgHeight: f32,
        targetRect: crate::UnityEngine::Rect,
        sliceLTRB: crate::UnityEngine::Vector4,
        tint: crate::UnityEngine::Color,
        colorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::MeshWriteDataInterface> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::UnityEngine::UIElements::Vertex,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u16>>,
                            f32,
                            f32,
                            crate::UnityEngine::Rect,
                            crate::UnityEngine::Vector4,
                            crate::UnityEngine::Color,
                            crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
                        ), (), crate::UnityEngine::UIElements::MeshWriteDataInterface, 8usize>(
                            "MakeVectorGraphics9SliceBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeVectorGraphics9SliceBackground",
                                8usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::MeshWriteDataInterface = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    svgVertices,
                    svgIndices,
                    svgWidth,
                    svgHeight,
                    targetRect,
                    sliceLTRB,
                    tint,
                    colorPage,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn MakeVectorGraphics9SliceBackground_Injected(
        svgVertices: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
        svgIndices: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
        svgWidth: f32,
        svgHeight: f32,
        targetRect: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rect>,
        sliceLTRB: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector4>,
        tint: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Color>,
        colorPage: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
        >,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshWriteDataInterface,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            f32,
                            f32,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rect>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector4>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Color>,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::MeshWriteDataInterface,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 9usize>(
                            "MakeVectorGraphics9SliceBackground_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeVectorGraphics9SliceBackground_Injected",
                                9usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    svgVertices,
                    svgIndices,
                    svgWidth,
                    svgHeight,
                    targetRect,
                    sliceLTRB,
                    tint,
                    colorPage,
                    ret,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn MakeVectorGraphicsStretchBackground(
        svgVertices: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::UIElements::Vertex>,
        >,
        svgIndices: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u16>>,
        svgWidth: f32,
        svgHeight: f32,
        targetRect: crate::UnityEngine::Rect,
        sourceUV: crate::UnityEngine::Rect,
        scaleMode: crate::UnityEngine::ScaleMode,
        tint: crate::UnityEngine::Color,
        colorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::MeshWriteDataInterface> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::UnityEngine::UIElements::Vertex,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u16>>,
                            f32,
                            f32,
                            crate::UnityEngine::Rect,
                            crate::UnityEngine::Rect,
                            crate::UnityEngine::ScaleMode,
                            crate::UnityEngine::Color,
                            crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
                        ), (), crate::UnityEngine::UIElements::MeshWriteDataInterface, 9usize>(
                            "MakeVectorGraphicsStretchBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeVectorGraphicsStretchBackground",
                                9usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::MeshWriteDataInterface = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    svgVertices,
                    svgIndices,
                    svgWidth,
                    svgHeight,
                    targetRect,
                    sourceUV,
                    scaleMode,
                    tint,
                    colorPage,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn MakeVectorGraphicsStretchBackground_Injected(
        svgVertices: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
        svgIndices: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
        svgWidth: f32,
        svgHeight: f32,
        targetRect: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rect>,
        sourceUV: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rect>,
        scaleMode: crate::UnityEngine::ScaleMode,
        tint: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Color>,
        colorPage: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
        >,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::MeshWriteDataInterface,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            f32,
                            f32,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rect>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rect>,
                            crate::UnityEngine::ScaleMode,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Color>,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::MeshWriteDataInterface,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 10usize>(
                            "MakeVectorGraphicsStretchBackground_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MakeVectorGraphicsStretchBackground_Injected",
                                10usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    svgVertices,
                    svgIndices,
                    svgWidth,
                    svgHeight,
                    targetRect,
                    sourceUV,
                    scaleMode,
                    tint,
                    colorPage,
                    ret,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::MeshBuilderNative
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::MeshBuilderNative
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct MeshBuilderNative_NativeBorderParams {
    pub rect: crate::UnityEngine::Rect,
    pub leftColor: crate::UnityEngine::Color,
    pub topColor: crate::UnityEngine::Color,
    pub rightColor: crate::UnityEngine::Color,
    pub bottomColor: crate::UnityEngine::Color,
    pub leftWidth: f32,
    pub topWidth: f32,
    pub rightWidth: f32,
    pub bottomWidth: f32,
    pub topLeftRadius: crate::UnityEngine::Vector2,
    pub topRightRadius: crate::UnityEngine::Vector2,
    pub bottomRightRadius: crate::UnityEngine::Vector2,
    pub bottomLeftRadius: crate::UnityEngine::Vector2,
    pub leftColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
    pub topColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
    pub rightColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
    pub bottomColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "MeshBuilderNative/NativeBorderParams";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements",
                "MeshBuilderNative/NativeBorderParams",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements", "MeshBuilderNative/NativeBorderParams"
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
impl crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams {}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct MeshBuilderNative_NativeColorPage {
    pub isValid: i32,
    pub pageAndID: crate::UnityEngine::Color32,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "MeshBuilderNative/NativeColorPage";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements",
                "MeshBuilderNative/NativeColorPage",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements", "MeshBuilderNative/NativeColorPage"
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
impl crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage {}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct MeshBuilderNative_NativeRectParams {
    pub rect: crate::UnityEngine::Rect,
    pub subRect: crate::UnityEngine::Rect,
    pub uv: crate::UnityEngine::Rect,
    pub color: crate::UnityEngine::Color,
    pub scaleMode: crate::UnityEngine::ScaleMode,
    pub backgroundRepeatInstanceList: crate::System::IntPtr,
    pub backgroundRepeatInstanceListStartIndex: i32,
    pub backgroundRepeatInstanceListEndIndex: i32,
    pub topLeftRadius: crate::UnityEngine::Vector2,
    pub topRightRadius: crate::UnityEngine::Vector2,
    pub bottomRightRadius: crate::UnityEngine::Vector2,
    pub bottomLeftRadius: crate::UnityEngine::Vector2,
    pub backgroundRepeatRect: crate::UnityEngine::Rect,
    pub texture: crate::System::IntPtr,
    pub sprite: crate::System::IntPtr,
    pub vectorImage: crate::System::IntPtr,
    pub spriteTexture: crate::System::IntPtr,
    pub spriteVertices: crate::System::IntPtr,
    pub spriteUVs: crate::System::IntPtr,
    pub spriteTriangles: crate::System::IntPtr,
    pub spriteGeomRect: crate::UnityEngine::Rect,
    pub contentSize: crate::UnityEngine::Vector2,
    pub textureSize: crate::UnityEngine::Vector2,
    pub texturePixelsPerPoint: f32,
    pub leftSlice: i32,
    pub topSlice: i32,
    pub rightSlice: i32,
    pub bottomSlice: i32,
    pub sliceScale: f32,
    pub rectInset: crate::UnityEngine::Vector4,
    pub colorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
    pub meshFlags: i32,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "MeshBuilderNative/NativeRectParams";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements",
                "MeshBuilderNative/NativeRectParams",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements", "MeshBuilderNative/NativeRectParams"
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
impl crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams {}
