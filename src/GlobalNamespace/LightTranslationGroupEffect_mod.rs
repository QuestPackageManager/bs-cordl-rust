#[cfg(feature = "cordl_class_LightTranslationGroupEffect")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LightTranslationGroupEffect {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _beatmapCallbacksController:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
    pub _handler: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LightTranslationEventHandler>,
    pub _lightTranslationXBeatmapEventCallbackWrapper:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
    pub _lightTranslationYBeatmapEventCallbackWrapper:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
    pub _lightTranslationZBeatmapEventCallbackWrapper:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::LightTranslationGroupEffect {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LightTranslationGroupEffect";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "LightTranslationGroupEffect")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "LightTranslationGroupEffect")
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
#[cfg(feature = "LightTranslationGroupEffect")]
impl std::ops::Deref for crate::GlobalNamespace::LightTranslationGroupEffect {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LightTranslationGroupEffect")]
impl std::ops::DerefMut for crate::GlobalNamespace::LightTranslationGroupEffect {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LightTranslationGroupEffect")]
impl crate::GlobalNamespace::LightTranslationGroupEffect {
    #[cfg(feature = "LightTranslationGroupEffect+InitData")]
    pub type InitData = crate::GlobalNamespace::LightTranslationGroupEffect_InitData;
    pub fn Cleanup(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Cleanup")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Cleanup",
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
    pub fn New(
        initData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::LightTranslationGroupEffect_InitData,
        >,
        tweeningManager: quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
        beatmapCallbacksController: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::BeatmapCallbacksController,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::LightTranslationGroupEffect_InitData,
                        >,
                        quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
                        quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::BeatmapCallbacksController,
                        >,
                    ), (), (), 3usize>(".ctor")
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
                (initData, tweeningManager, beatmapCallbacksController),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        initData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::LightTranslationGroupEffect_InitData,
        >,
        tweeningManager: quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
        beatmapCallbacksController: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::BeatmapCallbacksController,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::LightTranslationGroupEffect_InitData,
                            >,
                            quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::BeatmapCallbacksController,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (initData, tweeningManager, beatmapCallbacksController),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightTranslationGroupEffect
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightTranslationGroupEffect
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect+InitData")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LightTranslationGroupEffect_InitData {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub groupId: i32,
    pub elementId: i32,
    pub xMirrored: bool,
    pub yMirrored: bool,
    pub zMirrored: bool,
    pub xTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
    pub yTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
    pub zTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
    pub xTranslationLimits: crate::UnityEngine::Vector2,
    pub xDistributionLimits: crate::UnityEngine::Vector2,
    pub yTranslationLimits: crate::UnityEngine::Vector2,
    pub yDistributionLimits: crate::UnityEngine::Vector2,
    pub zTranslationLimits: crate::UnityEngine::Vector2,
    pub zDistributionLimits: crate::UnityEngine::Vector2,
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect+InitData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::LightTranslationGroupEffect_InitData
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LightTranslationGroupEffect/InitData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "LightTranslationGroupEffect/InitData")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "LightTranslationGroupEffect/InitData"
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
#[cfg(feature = "LightTranslationGroupEffect+InitData")]
impl std::ops::Deref for crate::GlobalNamespace::LightTranslationGroupEffect_InitData {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LightTranslationGroupEffect+InitData")]
impl std::ops::DerefMut for crate::GlobalNamespace::LightTranslationGroupEffect_InitData {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LightTranslationGroupEffect+InitData")]
impl crate::GlobalNamespace::LightTranslationGroupEffect_InitData {
    pub fn New(
        groupId: i32,
        elementId: i32,
        xMirrored: bool,
        yMirrored: bool,
        zMirrored: bool,
        xTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        yTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        zTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        xTranslationLimits: crate::UnityEngine::Vector2,
        xDistributionLimits: crate::UnityEngine::Vector2,
        yTranslationLimits: crate::UnityEngine::Vector2,
        yDistributionLimits: crate::UnityEngine::Vector2,
        zTranslationLimits: crate::UnityEngine::Vector2,
        zDistributionLimits: crate::UnityEngine::Vector2,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        i32,
                        i32,
                        bool,
                        bool,
                        bool,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                        crate::UnityEngine::Vector2,
                        crate::UnityEngine::Vector2,
                        crate::UnityEngine::Vector2,
                        crate::UnityEngine::Vector2,
                        crate::UnityEngine::Vector2,
                        crate::UnityEngine::Vector2,
                    ), (), (), 14usize>(".ctor")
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
                    groupId,
                    elementId,
                    xMirrored,
                    yMirrored,
                    zMirrored,
                    xTransform,
                    yTransform,
                    zTransform,
                    xTranslationLimits,
                    xDistributionLimits,
                    yTranslationLimits,
                    yDistributionLimits,
                    zTranslationLimits,
                    zDistributionLimits,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        groupId: i32,
        elementId: i32,
        xMirrored: bool,
        yMirrored: bool,
        zMirrored: bool,
        xTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        yTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        zTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        xTranslationLimits: crate::UnityEngine::Vector2,
        xDistributionLimits: crate::UnityEngine::Vector2,
        yTranslationLimits: crate::UnityEngine::Vector2,
        yDistributionLimits: crate::UnityEngine::Vector2,
        zTranslationLimits: crate::UnityEngine::Vector2,
        zDistributionLimits: crate::UnityEngine::Vector2,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            i32,
                            i32,
                            bool,
                            bool,
                            bool,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            crate::UnityEngine::Vector2,
                            crate::UnityEngine::Vector2,
                            crate::UnityEngine::Vector2,
                            crate::UnityEngine::Vector2,
                            crate::UnityEngine::Vector2,
                            crate::UnityEngine::Vector2,
                        ), (), quest_hook::libil2cpp::Void, 14usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                14usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    groupId,
                    elementId,
                    xMirrored,
                    yMirrored,
                    zMirrored,
                    xTransform,
                    yTransform,
                    zTransform,
                    xTranslationLimits,
                    xDistributionLimits,
                    yTranslationLimits,
                    yDistributionLimits,
                    zTranslationLimits,
                    zDistributionLimits,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect+InitData")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightTranslationGroupEffect_InitData
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect+InitData")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightTranslationGroupEffect_InitData
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
