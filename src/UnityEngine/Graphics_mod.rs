#[cfg(feature = "cordl_class_UnityEngine+Graphics")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct Graphics {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Graphics")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Graphics {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine";
    const CLASS_NAME: &'static str = "Graphics";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine", "Graphics")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "UnityEngine", "Graphics"))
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
#[cfg(feature = "UnityEngine+Graphics")]
impl std::ops::Deref for crate::UnityEngine::Graphics {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Graphics")]
impl std::ops::DerefMut for crate::UnityEngine::Graphics {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Graphics")]
impl crate::UnityEngine::Graphics {
    pub fn Blit2(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dest: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                        ), (), quest_hook::libil2cpp::Void, 2usize>("Blit2")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Blit2",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest))? };
        Ok(__cordl_ret.into())
    }
    pub fn Blit2_Injected(
        source: crate::System::IntPtr,
        dest: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr, crate::System::IntPtr),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("Blit2_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Blit2_Injected", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest))? };
        Ok(__cordl_ret.into())
    }
    pub fn Blit4(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dest: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        scale: crate::UnityEngine::Vector2,
        offset: crate::UnityEngine::Vector2,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            crate::UnityEngine::Vector2,
                            crate::UnityEngine::Vector2,
                        ), (), quest_hook::libil2cpp::Void, 4usize>("Blit4")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Blit4",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest, scale, offset))? };
        Ok(__cordl_ret.into())
    }
    pub fn Blit4_Injected(
        source: crate::System::IntPtr,
        dest: crate::System::IntPtr,
        scale: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector2>,
        offset: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector2>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector2>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector2>,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "Blit4_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Blit4_Injected",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest, scale, offset))? };
        Ok(__cordl_ret.into())
    }
    pub fn Blit_Material3(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dest: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        mat: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                        ), (), quest_hook::libil2cpp::Void, 3usize>("Blit")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Blit",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest, mat))? };
        Ok(__cordl_ret.into())
    }
    pub fn Blit_Material_i32_2(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dest: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        mat: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        pass: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 4usize>("Blit")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Blit",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest, mat, pass))? };
        Ok(__cordl_ret.into())
    }
    pub fn Blit_Texture_RenderTexture0(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dest: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                        ), (), quest_hook::libil2cpp::Void, 2usize>("Blit")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Blit",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest))? };
        Ok(__cordl_ret.into())
    }
    pub fn Blit_Vector2_Vector2_1(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dest: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        scale: crate::UnityEngine::Vector2,
        offset: crate::UnityEngine::Vector2,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            crate::UnityEngine::Vector2,
                            crate::UnityEngine::Vector2,
                        ), (), quest_hook::libil2cpp::Void, 4usize>("Blit")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Blit",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest, scale, offset))? };
        Ok(__cordl_ret.into())
    }
    pub fn CheckLoadActionValid(
        load: crate::UnityEngine::Rendering::RenderBufferLoadAction,
        bufferType: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::Rendering::RenderBufferLoadAction,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "CheckLoadActionValid"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CheckLoadActionValid",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (load, bufferType))? };
        Ok(__cordl_ret.into())
    }
    pub fn CheckStoreActionValid(
        store: crate::UnityEngine::Rendering::RenderBufferStoreAction,
        bufferType: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::Rendering::RenderBufferStoreAction,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "CheckStoreActionValid"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CheckStoreActionValid",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (store, bufferType))? };
        Ok(__cordl_ret.into())
    }
    pub fn ClearRandomWriteTargets() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "ClearRandomWriteTargets",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ClearRandomWriteTargets",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn CopyTexture_Region(
        src: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        srcElement: i32,
        srcMip: i32,
        srcX: i32,
        srcY: i32,
        srcWidth: i32,
        srcHeight: i32,
        dst: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dstElement: i32,
        dstMip: i32,
        dstX: i32,
        dstY: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "CopyTexture_Region"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyTexture_Region",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    src, srcElement, srcMip, srcX, srcY, srcWidth, srcHeight, dst, dstElement,
                    dstMip, dstX, dstY,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CopyTexture_Region_Injected(
        src: crate::System::IntPtr,
        srcElement: i32,
        srcMip: i32,
        srcX: i32,
        srcY: i32,
        srcWidth: i32,
        srcHeight: i32,
        dst: crate::System::IntPtr,
        dstElement: i32,
        dstMip: i32,
        dstX: i32,
        dstY: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            crate::System::IntPtr,
                            i32,
                            i32,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "CopyTexture_Region_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyTexture_Region_Injected",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    src, srcElement, srcMip, srcX, srcY, srcWidth, srcHeight, dst, dstElement,
                    dstMip, dstX, dstY,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CopyTexture_Slice(
        src: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        srcElement: i32,
        srcMip: i32,
        dst: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dstElement: i32,
        dstMip: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "CopyTexture_Slice"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyTexture_Slice",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (src, srcElement, srcMip, dst, dstElement, dstMip))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CopyTexture_Slice_Injected(
        src: crate::System::IntPtr,
        srcElement: i32,
        srcMip: i32,
        dst: crate::System::IntPtr,
        dstElement: i32,
        dstMip: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            i32,
                            i32,
                            crate::System::IntPtr,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "CopyTexture_Slice_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyTexture_Slice_Injected",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (src, srcElement, srcMip, dst, dstElement, dstMip))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CopyTexture_Texture0(
        src: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        srcElement: i32,
        srcMip: i32,
        dst: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dstElement: i32,
        dstMip: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "CopyTexture"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyTexture",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (src, srcElement, srcMip, dst, dstElement, dstMip))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CopyTexture_i32_i32_Texture_i32_i32_i32_i32_1(
        src: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        srcElement: i32,
        srcMip: i32,
        srcX: i32,
        srcY: i32,
        srcWidth: i32,
        srcHeight: i32,
        dst: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dstElement: i32,
        dstMip: i32,
        dstX: i32,
        dstY: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "CopyTexture"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyTexture",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    src, srcElement, srcMip, srcX, srcY, srcWidth, srcHeight, dst, dstElement,
                    dstMip, dstX, dstY,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMeshInstancedIndirect_LightProbeProxyVolume0(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        bounds: crate::UnityEngine::Bounds,
        bufferWithArgs: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeBuffer>,
        argsOffset: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            crate::UnityEngine::Bounds,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeBuffer>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
                        ), (), quest_hook::libil2cpp::Void, 13usize>(
                            "DrawMeshInstancedIndirect"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMeshInstancedIndirect",
                                13usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    material,
                    bounds,
                    bufferWithArgs,
                    argsOffset,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMeshInstancedIndirect_Mesh_i32_Material_Bounds_ComputeBuffer_i32_MaterialPropertyBlock_ShadowCastingMode__cordl_bool_i32_Camera_LightProbeUsage1(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        bounds: crate::UnityEngine::Bounds,
        bufferWithArgs: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeBuffer>,
        argsOffset: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            crate::UnityEngine::Bounds,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeBuffer>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "DrawMeshInstancedIndirect"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMeshInstancedIndirect",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    material,
                    bounds,
                    bufferWithArgs,
                    argsOffset,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                    lightProbeUsage,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMeshInstanced_Camera2(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        matrices: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
        >,
        count: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
                            >,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                        ), (), quest_hook::libil2cpp::Void, 10usize>(
                            "DrawMeshInstanced"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMeshInstanced",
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
                    mesh,
                    submeshIndex,
                    material,
                    matrices,
                    count,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMeshInstanced_Camera_LightProbeUsage_LightProbeProxyVolume0(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        matrices: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
        >,
        count: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
                            >,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "DrawMeshInstanced"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMeshInstanced",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    material,
                    matrices,
                    count,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMeshInstanced_Mesh_i32_Material_Il2CppArray_i32_MaterialPropertyBlock_ShadowCastingMode__cordl_bool_i32_1(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        matrices: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
        >,
        count: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
                            >,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 9usize>(
                            "DrawMeshInstanced"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMeshInstanced",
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
                    mesh,
                    submeshIndex,
                    material,
                    matrices,
                    count,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMeshNow(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        matrix: crate::UnityEngine::Matrix4x4,
        materialIndex: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            crate::UnityEngine::Matrix4x4,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "DrawMeshNow"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMeshNow",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (mesh, matrix, materialIndex))? };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMesh_Matrix4x4_Material_i32_Camera_i32_MaterialPropertyBlock2(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        matrix: crate::UnityEngine::Matrix4x4,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        submeshIndex: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            crate::UnityEngine::Matrix4x4,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(
                            "DrawMesh"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMesh",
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
                    mesh,
                    matrix,
                    material,
                    layer,
                    camera,
                    submeshIndex,
                    properties,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMesh_Matrix4x4_Material_i32_Camera_i32_MaterialPropertyBlock_ShadowCastingMode__cordl_bool_Transform_LightProbeUsage_LightProbeProxyVolume0(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        matrix: crate::UnityEngine::Matrix4x4,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        submeshIndex: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        probeAnchor: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            crate::UnityEngine::Matrix4x4,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "DrawMesh"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMesh",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    matrix,
                    material,
                    layer,
                    camera,
                    submeshIndex,
                    properties,
                    castShadows,
                    receiveShadows,
                    probeAnchor,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawMesh_Vector3_Quaternion_Material_i32_Camera1(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        position: crate::UnityEngine::Vector3,
        rotation: crate::UnityEngine::Quaternion,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            crate::UnityEngine::Vector3,
                            crate::UnityEngine::Quaternion,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "DrawMesh"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "DrawMesh",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (mesh, position, rotation, material, layer, camera))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn DrawProceduralNow(
        topology: crate::UnityEngine::MeshTopology,
        vertexCount: i32,
        instanceCount: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::MeshTopology, i32, i32),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >("DrawProceduralNow")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DrawProceduralNow", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (topology, vertexCount, instanceCount))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ExecuteCommandBuffer(
        buffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::CommandBuffer,
                            >), (), quest_hook::libil2cpp::Void, 1usize>(
                                "ExecuteCommandBuffer"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ExecuteCommandBuffer",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn ExecuteCommandBuffer_Injected(
        buffer: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("ExecuteCommandBuffer_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ExecuteCommandBuffer_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetMinOpenGLESVersion(
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Rendering::OpenGLESVersion> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::UnityEngine::Rendering::OpenGLESVersion,
                            0usize,
                        >("GetMinOpenGLESVersion")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetMinOpenGLESVersion", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::OpenGLESVersion =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetPreserveFramebufferAlpha() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>("GetPreserveFramebufferAlpha")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetPreserveFramebufferAlpha",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_BlitMaterial5(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        dest: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        mat: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        pass: i32,
        setRT: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            i32,
                            bool,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Internal_BlitMaterial5"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_BlitMaterial5",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest, mat, pass, setRT))? };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_BlitMaterial5_Injected(
        source: crate::System::IntPtr,
        dest: crate::System::IntPtr,
        mat: crate::System::IntPtr,
        pass: i32,
        setRT: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                            i32,
                            bool,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Internal_BlitMaterial5_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_BlitMaterial5_Injected",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (source, dest, mat, pass, setRT))? };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMesh(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        matrix: crate::UnityEngine::Matrix4x4,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        probeAnchor: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            crate::UnityEngine::Matrix4x4,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "Internal_DrawMesh"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMesh",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    matrix,
                    material,
                    layer,
                    camera,
                    properties,
                    castShadows,
                    receiveShadows,
                    probeAnchor,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMeshInstanced(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        matrices: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
        >,
        count: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Matrix4x4>,
                            >,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "Internal_DrawMeshInstanced"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMeshInstanced",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    material,
                    matrices,
                    count,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMeshInstancedIndirect(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        submeshIndex: i32,
        material: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
        bounds: crate::UnityEngine::Bounds,
        bufferWithArgs: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeBuffer>,
        argsOffset: i32,
        properties: quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
                            crate::UnityEngine::Bounds,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeBuffer>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::LightProbeProxyVolume>,
                        ), (), quest_hook::libil2cpp::Void, 13usize>(
                            "Internal_DrawMeshInstancedIndirect",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMeshInstancedIndirect",
                                13usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    material,
                    bounds,
                    bufferWithArgs,
                    argsOffset,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMeshInstancedIndirect_Injected(
        mesh: crate::System::IntPtr,
        submeshIndex: i32,
        material: crate::System::IntPtr,
        bounds: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Bounds>,
        bufferWithArgs: crate::System::IntPtr,
        argsOffset: i32,
        properties: crate::System::IntPtr,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: crate::System::IntPtr,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            i32,
                            crate::System::IntPtr,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Bounds>,
                            crate::System::IntPtr,
                            i32,
                            crate::System::IntPtr,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            crate::System::IntPtr,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            crate::System::IntPtr,
                        ), (), quest_hook::libil2cpp::Void, 13usize>(
                            "Internal_DrawMeshInstancedIndirect_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMeshInstancedIndirect_Injected",
                                13usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    material,
                    bounds,
                    bufferWithArgs,
                    argsOffset,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMeshInstanced_Injected(
        mesh: crate::System::IntPtr,
        submeshIndex: i32,
        material: crate::System::IntPtr,
        matrices: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>,
        count: i32,
        properties: crate::System::IntPtr,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        layer: i32,
        camera: crate::System::IntPtr,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            i32,
                            crate::System::IntPtr,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            i32,
                            crate::System::IntPtr,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            i32,
                            crate::System::IntPtr,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            crate::System::IntPtr,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "Internal_DrawMeshInstanced_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMeshInstanced_Injected",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    material,
                    matrices,
                    count,
                    properties,
                    castShadows,
                    receiveShadows,
                    layer,
                    camera,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMeshNow2(
        mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
        subsetIndex: i32,
        matrix: crate::UnityEngine::Matrix4x4,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            i32,
                            crate::UnityEngine::Matrix4x4,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "Internal_DrawMeshNow2"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMeshNow2",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (mesh, subsetIndex, matrix))? };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMeshNow2_Injected(
        mesh: crate::System::IntPtr,
        subsetIndex: i32,
        matrix: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Matrix4x4>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            i32,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Matrix4x4>,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "Internal_DrawMeshNow2_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMeshNow2_Injected",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (mesh, subsetIndex, matrix))? };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawMesh_Injected(
        mesh: crate::System::IntPtr,
        submeshIndex: i32,
        matrix: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Matrix4x4>,
        material: crate::System::IntPtr,
        layer: i32,
        camera: crate::System::IntPtr,
        properties: crate::System::IntPtr,
        castShadows: crate::UnityEngine::Rendering::ShadowCastingMode,
        receiveShadows: bool,
        probeAnchor: crate::System::IntPtr,
        lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
        lightProbeProxyVolume: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            i32,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Matrix4x4>,
                            crate::System::IntPtr,
                            i32,
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                            crate::UnityEngine::Rendering::ShadowCastingMode,
                            bool,
                            crate::System::IntPtr,
                            crate::UnityEngine::Rendering::LightProbeUsage,
                            crate::System::IntPtr,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "Internal_DrawMesh_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_DrawMesh_Injected",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    mesh,
                    submeshIndex,
                    matrix,
                    material,
                    layer,
                    camera,
                    properties,
                    castShadows,
                    receiveShadows,
                    probeAnchor,
                    lightProbeUsage,
                    lightProbeProxyVolume,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_DrawProceduralNow(
        topology: crate::UnityEngine::MeshTopology,
        vertexCount: i32,
        instanceCount: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::MeshTopology, i32, i32),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >("Internal_DrawProceduralNow")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Internal_DrawProceduralNow", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (topology, vertexCount, instanceCount))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_GetMaxDrawMeshInstanceCount() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>(
                            "Internal_GetMaxDrawMeshInstanceCount",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_GetMaxDrawMeshInstanceCount",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_SetMRTFullSetup(
        color: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::RenderBuffer>,
        >,
        depth: crate::UnityEngine::RenderBuffer,
        mip: i32,
        face: crate::UnityEngine::CubemapFace,
        depthSlice: i32,
        colorLA: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                crate::UnityEngine::Rendering::RenderBufferLoadAction,
            >,
        >,
        colorSA: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                crate::UnityEngine::Rendering::RenderBufferStoreAction,
            >,
        >,
        depthLA: crate::UnityEngine::Rendering::RenderBufferLoadAction,
        depthSA: crate::UnityEngine::Rendering::RenderBufferStoreAction,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::UnityEngine::RenderBuffer,
                                >,
                            >,
                            crate::UnityEngine::RenderBuffer,
                            i32,
                            crate::UnityEngine::CubemapFace,
                            i32,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::UnityEngine::Rendering::RenderBufferLoadAction,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::UnityEngine::Rendering::RenderBufferStoreAction,
                                >,
                            >,
                            crate::UnityEngine::Rendering::RenderBufferLoadAction,
                            crate::UnityEngine::Rendering::RenderBufferStoreAction,
                        ), (), quest_hook::libil2cpp::Void, 9usize>(
                            "Internal_SetMRTFullSetup"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_SetMRTFullSetup",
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
                    color, depth, mip, face, depthSlice, colorLA, colorSA, depthLA, depthSA,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_SetMRTFullSetup_Injected(
        color: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>,
        depth: quest_hook::libil2cpp::ByRef<crate::UnityEngine::RenderBuffer>,
        mip: i32,
        face: crate::UnityEngine::CubemapFace,
        depthSlice: i32,
        colorLA: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>,
        colorSA: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>,
        depthLA: crate::UnityEngine::Rendering::RenderBufferLoadAction,
        depthSA: crate::UnityEngine::Rendering::RenderBufferStoreAction,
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
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::RenderBuffer>,
                            i32,
                            crate::UnityEngine::CubemapFace,
                            i32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            crate::UnityEngine::Rendering::RenderBufferLoadAction,
                            crate::UnityEngine::Rendering::RenderBufferStoreAction,
                        ), (), quest_hook::libil2cpp::Void, 9usize>(
                            "Internal_SetMRTFullSetup_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_SetMRTFullSetup_Injected",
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
                    color, depth, mip, face, depthSlice, colorLA, colorSA, depthLA, depthSA,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_SetNullRT() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "Internal_SetNullRT",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_SetNullRT",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_SetRTSimple(
        color: crate::UnityEngine::RenderBuffer,
        depth: crate::UnityEngine::RenderBuffer,
        mip: i32,
        face: crate::UnityEngine::CubemapFace,
        depthSlice: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::RenderBuffer,
                            crate::UnityEngine::RenderBuffer,
                            i32,
                            crate::UnityEngine::CubemapFace,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Internal_SetRTSimple"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_SetRTSimple",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (color, depth, mip, face, depthSlice))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_SetRTSimple_Injected(
        color: quest_hook::libil2cpp::ByRef<crate::UnityEngine::RenderBuffer>,
        depth: quest_hook::libil2cpp::ByRef<crate::UnityEngine::RenderBuffer>,
        mip: i32,
        face: crate::UnityEngine::CubemapFace,
        depthSlice: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::RenderBuffer>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::RenderBuffer>,
                            i32,
                            crate::UnityEngine::CubemapFace,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Internal_SetRTSimple_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_SetRTSimple_Injected",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (color, depth, mip, face, depthSlice))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTargetImpl_RenderBuffer_RenderBuffer_i32_CubemapFace_i32_1(
        colorBuffer: crate::UnityEngine::RenderBuffer,
        depthBuffer: crate::UnityEngine::RenderBuffer,
        mipLevel: i32,
        face: crate::UnityEngine::CubemapFace,
        depthSlice: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::RenderBuffer,
                            crate::UnityEngine::RenderBuffer,
                            i32,
                            crate::UnityEngine::CubemapFace,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "SetRenderTargetImpl"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetRenderTargetImpl",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (colorBuffer, depthBuffer, mipLevel, face, depthSlice))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTargetImpl_RenderTargetSetup0(
        setup: crate::UnityEngine::RenderTargetSetup,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::RenderTargetSetup),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("SetRenderTargetImpl")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SetRenderTargetImpl", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (setup))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTargetImpl_RenderTexture_i32_CubemapFace_i32_2(
        rt: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        mipLevel: i32,
        face: crate::UnityEngine::CubemapFace,
        depthSlice: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            i32,
                            crate::UnityEngine::CubemapFace,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "SetRenderTargetImpl"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetRenderTargetImpl",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (rt, mipLevel, face, depthSlice))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTarget_RenderTargetSetup1(
        setup: crate::UnityEngine::RenderTargetSetup,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::RenderTargetSetup),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("SetRenderTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SetRenderTarget", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (setup))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTarget_RenderTexture2(
        rt: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::RenderTexture,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("SetRenderTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SetRenderTarget", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (rt))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTarget_RenderTexture_i32_3(
        rt: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        mipLevel: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "SetRenderTarget"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetRenderTarget",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (rt, mipLevel))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTarget_RenderTexture_i32_CubemapFace4(
        rt: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        mipLevel: i32,
        face: crate::UnityEngine::CubemapFace,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            i32,
                            crate::UnityEngine::CubemapFace,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "SetRenderTarget"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetRenderTarget",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (rt, mipLevel, face))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetRenderTarget_RenderTexture_i32_CubemapFace_i32_0(
        rt: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        mipLevel: i32,
        face: crate::UnityEngine::CubemapFace,
        depthSlice: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            i32,
                            crate::UnityEngine::CubemapFace,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "SetRenderTarget"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetRenderTarget",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (rt, mipLevel, face, depthSlice))? };
        Ok(__cordl_ret.into())
    }
    pub fn get_activeTier(
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Rendering::GraphicsTier> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::UnityEngine::Rendering::GraphicsTier,
                            0usize,
                        >("get_activeTier")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_activeTier", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::GraphicsTier =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_minOpenGLESVersion(
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Rendering::OpenGLESVersion> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::UnityEngine::Rendering::OpenGLESVersion,
                            0usize,
                        >("get_minOpenGLESVersion")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_minOpenGLESVersion", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::OpenGLESVersion =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_preserveFramebufferAlpha() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>("get_preserveFramebufferAlpha")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_preserveFramebufferAlpha",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn set_activeTier(
        value: crate::UnityEngine::Rendering::GraphicsTier,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::Rendering::GraphicsTier),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("set_activeTier")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "set_activeTier", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Graphics")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::Graphics {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Graphics")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::Graphics {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
