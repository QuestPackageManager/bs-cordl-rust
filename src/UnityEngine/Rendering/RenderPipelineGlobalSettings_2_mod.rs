#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct RenderPipelineGlobalSettings_2<
    TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type,
    TRenderPipeline: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: crate::UnityEngine::Rendering::RenderPipelineGlobalSettings,
    __cordl_phantom_TGlobalRenderPipelineSettings:
        std::marker::PhantomData<TGlobalRenderPipelineSettings>,
    __cordl_phantom_TRenderPipeline: std::marker::PhantomData<TRenderPipeline>,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
unsafe impl<
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type,
        TRenderPipeline: quest_hook::libil2cpp::Type,
    > quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::RenderPipelineGlobalSettings_2<
        TGlobalRenderPipelineSettings,
        TRenderPipeline,
    >
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "RenderPipelineGlobalSettings`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "RenderPipelineGlobalSettings`2",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "RenderPipelineGlobalSettings`2"
                )
            })
            .make_generic::<(TGlobalRenderPipelineSettings, TRenderPipeline)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "UnityEngine.Rendering", "RenderPipelineGlobalSettings`2"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "UnityEngine.Rendering", "RenderPipelineGlobalSettings`2"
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
#[cfg(feature = "UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
impl<
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type,
        TRenderPipeline: quest_hook::libil2cpp::Type,
    > std::ops::Deref
    for crate::UnityEngine::Rendering::RenderPipelineGlobalSettings_2<
        TGlobalRenderPipelineSettings,
        TRenderPipeline,
    >
{
    type Target = crate::UnityEngine::Rendering::RenderPipelineGlobalSettings;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
impl<
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type,
        TRenderPipeline: quest_hook::libil2cpp::Type,
    > std::ops::DerefMut
    for crate::UnityEngine::Rendering::RenderPipelineGlobalSettings_2<
        TGlobalRenderPipelineSettings,
        TRenderPipeline,
    >
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
impl<
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type,
        TRenderPipeline: quest_hook::libil2cpp::Type,
    >
    crate::UnityEngine::Rendering::RenderPipelineGlobalSettings_2<
        TGlobalRenderPipelineSettings,
        TRenderPipeline,
    >
{
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderPipeline: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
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
    pub fn Reset(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderPipeline: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 9u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 9u16, "Reset"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderPipeline: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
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
    pub fn get_instance() -> quest_hook::libil2cpp::Result<TGlobalRenderPipelineSettings>
    where
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderPipeline: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), TGlobalRenderPipelineSettings, 0usize>(
                            "get_instance",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_instance",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: TGlobalRenderPipelineSettings =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
impl<
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type,
        TRenderPipeline: quest_hook::libil2cpp::Type,
    > AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RenderPipelineGlobalSettings_2<
        TGlobalRenderPipelineSettings,
        TRenderPipeline,
    >
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGlobalSettings_2")]
impl<
        TGlobalRenderPipelineSettings: quest_hook::libil2cpp::Type,
        TRenderPipeline: quest_hook::libil2cpp::Type,
    > AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RenderPipelineGlobalSettings_2<
        TGlobalRenderPipelineSettings,
        TRenderPipeline,
    >
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
