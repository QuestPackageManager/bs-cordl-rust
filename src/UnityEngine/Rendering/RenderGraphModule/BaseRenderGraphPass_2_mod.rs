#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BaseRenderGraphPass_2<
    PassData: quest_hook::libil2cpp::Type,
    TRenderGraphContext: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass,
    pub data: PassData,
    pub renderFunc: quest_hook::libil2cpp::Gc<
        crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<
            PassData,
            TRenderGraphContext,
        >,
    >,
    __cordl_phantom_PassData: std::marker::PhantomData<PassData>,
    __cordl_phantom_TRenderGraphContext: std::marker::PhantomData<TRenderGraphContext>,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
unsafe impl<PassData: quest_hook::libil2cpp::Type, TRenderGraphContext: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<
        PassData,
        TRenderGraphContext,
    >
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.RenderGraphModule";
    const CLASS_NAME: &'static str = "BaseRenderGraphPass`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.RenderGraphModule",
                "BaseRenderGraphPass`2",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.RenderGraphModule", "BaseRenderGraphPass`2"
                )
            })
            .make_generic::<(PassData, TRenderGraphContext)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "UnityEngine.Rendering.RenderGraphModule", "BaseRenderGraphPass`2"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "UnityEngine.Rendering.RenderGraphModule", "BaseRenderGraphPass`2"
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
#[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
impl<PassData: quest_hook::libil2cpp::Type, TRenderGraphContext: quest_hook::libil2cpp::Type>
    std::ops::Deref
    for crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<
        PassData,
        TRenderGraphContext,
    >
{
    type Target = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
impl<PassData: quest_hook::libil2cpp::Type, TRenderGraphContext: quest_hook::libil2cpp::Type>
    std::ops::DerefMut
    for crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<
        PassData,
        TRenderGraphContext,
    >
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
impl<PassData: quest_hook::libil2cpp::Type, TRenderGraphContext: quest_hook::libil2cpp::Type>
    crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<
        PassData,
        TRenderGraphContext,
    >
{
    pub fn GetRenderFuncHash(&mut self) -> quest_hook::libil2cpp::Result<i32>
    where
        PassData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderGraphContext: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 7u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    7u16, "GetRenderFuncHash"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn HasRenderFunc(&mut self) -> quest_hook::libil2cpp::Result<bool>
    where
        PassData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderGraphContext: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 6u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    6u16, "HasRenderFunc"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn Initialize(
        &mut self,
        passIndex: i32,
        passData: PassData,
        passName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        passType: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType,
        sampler: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        PassData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderGraphContext: quest_hook::libil2cpp::Type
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
                        .find_method::<(
                            i32,
                            PassData,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::ProfilingSampler,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Initialize"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Initialize",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (passIndex, passData, passName, passType, sampler))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        PassData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderGraphContext: quest_hook::libil2cpp::Type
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
    pub fn Release(
        &mut self,
        pool: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        PassData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderGraphContext: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Release"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (pool))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        PassData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TRenderGraphContext: quest_hook::libil2cpp::Type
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
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
impl<PassData: quest_hook::libil2cpp::Type, TRenderGraphContext: quest_hook::libil2cpp::Type>
    AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<
        PassData,
        TRenderGraphContext,
    >
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
impl<PassData: quest_hook::libil2cpp::Type, TRenderGraphContext: quest_hook::libil2cpp::Type>
    AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderGraphPass_2<
        PassData,
        TRenderGraphContext,
    >
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
