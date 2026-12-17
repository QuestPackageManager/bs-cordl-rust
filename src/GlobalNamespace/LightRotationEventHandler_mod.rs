#[cfg(feature = "cordl_class_LightRotationEventHandler")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LightRotationEventHandler {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _tweeningManager: quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
    pub _transformMask: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::List_1<
            crate::System::ValueTuple_2<
                quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                crate::UnityEngine::Vector3,
            >,
        >,
    >,
    pub _baseRotations: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::List_1<crate::UnityEngine::Quaternion>,
    >,
    pub _xRotationTween: quest_hook::libil2cpp::Gc<crate::Tweening::FloatTween>,
    pub _yRotationTween: quest_hook::libil2cpp::Gc<crate::Tweening::FloatTween>,
    pub _zRotationTween: quest_hook::libil2cpp::Gc<crate::Tweening::FloatTween>,
    pub _xMirrored: bool,
    pub _yMirrored: bool,
    pub _zMirrored: bool,
    pub _transformMode: crate::GlobalNamespace::CompositeTransformMode,
}
#[cfg(feature = "cordl_class_LightRotationEventHandler")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::LightRotationEventHandler {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LightRotationEventHandler";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "LightRotationEventHandler")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "LightRotationEventHandler"))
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
#[cfg(feature = "LightRotationEventHandler")]
impl std::ops::Deref for crate::GlobalNamespace::LightRotationEventHandler {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LightRotationEventHandler")]
impl std::ops::DerefMut for crate::GlobalNamespace::LightRotationEventHandler {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LightRotationEventHandler")]
impl crate::GlobalNamespace::LightRotationEventHandler {
    #[cfg(feature = "LightRotationEventHandler+InitData")]
    pub type InitData = crate::GlobalNamespace::LightRotationEventHandler_InitData;
    pub fn ApplyCurrentRotation(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "ApplyCurrentRotation",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ApplyCurrentRotation",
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
    pub fn ComputeTargetAngle(
        startAngle: f32,
        targetAngle: f32,
        loopCount: i32,
        rotationOrientation: crate::GlobalNamespace::LightRotationDirection,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            f32,
                            f32,
                            i32,
                            crate::GlobalNamespace::LightRotationDirection,
                        ), (), f32, 4usize>("ComputeTargetAngle")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ComputeTargetAngle",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (startAngle, targetAngle, loopCount, rotationOrientation),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn HandleRotationEvent(
        &mut self,
        currentEventData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::LightRotationBeatmapEventData,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::LightRotationBeatmapEventData,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "HandleRotationEvent"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HandleRotationEvent",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (currentEventData))? };
        Ok(__cordl_ret.into())
    }
    pub fn MaybeMirror(value: f32, mirrored: bool) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(f32, bool), (), f32, 2usize>("MaybeMirror")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MaybeMirror",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 =
            unsafe { cordl_method_info.invoke_unchecked((), (value, mirrored))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        initData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::LightRotationEventHandler_InitData,
        >,
        tweeningManager: quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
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
                            crate::GlobalNamespace::LightRotationEventHandler_InitData,
                        >,
                        quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
                    ), (), (), 2usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (initData, tweeningManager))?
        };
        Ok(__cordl_object.into())
    }
    pub fn ProcessAxisEvent(
        &mut self,
        rotationTween: quest_hook::libil2cpp::Gc<crate::Tweening::FloatTween>,
        currentEventData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::LightRotationBeatmapEventData,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::Tweening::FloatTween>,
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::LightRotationBeatmapEventData,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "ProcessAxisEvent"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ProcessAxisEvent",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (rotationTween, currentEventData))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetRotation(
        &mut self,
        _cordl__: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(f32), (), quest_hook::libil2cpp::Void, 1usize>(
                            "SetRotation",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetRotation",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (_cordl__))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetTweenData(
        tween: quest_hook::libil2cpp::Gc<crate::Tweening::FloatTween>,
        from: f32,
        to: f32,
        startTime: f32,
        endTime: f32,
        easeType: crate::GlobalNamespace::EaseType,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::Tweening::FloatTween>,
                            f32,
                            f32,
                            f32,
                            f32,
                            crate::GlobalNamespace::EaseType,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "SetTweenData"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetTweenData",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (tween, from, to, startTime, endTime, easeType))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        initData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::LightRotationEventHandler_InitData,
        >,
        tweeningManager: quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::LightRotationEventHandler_InitData,
                            >,
                            quest_hook::libil2cpp::Gc<crate::Tweening::SongTimeTweeningManager>,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (initData, tweeningManager))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LightRotationEventHandler")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightRotationEventHandler
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LightRotationEventHandler")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightRotationEventHandler
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LightRotationEventHandler+InitData")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LightRotationEventHandler_InitData {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub xMirrored: bool,
    pub yMirrored: bool,
    pub zMirrored: bool,
    pub xTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
    pub yTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
    pub zTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
    pub transformMode: crate::GlobalNamespace::CompositeTransformMode,
}
#[cfg(feature = "cordl_class_LightRotationEventHandler+InitData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::LightRotationEventHandler_InitData
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LightRotationEventHandler/InitData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "LightRotationEventHandler/InitData")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "LightRotationEventHandler/InitData"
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
#[cfg(feature = "LightRotationEventHandler+InitData")]
impl std::ops::Deref for crate::GlobalNamespace::LightRotationEventHandler_InitData {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LightRotationEventHandler+InitData")]
impl std::ops::DerefMut for crate::GlobalNamespace::LightRotationEventHandler_InitData {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LightRotationEventHandler+InitData")]
impl crate::GlobalNamespace::LightRotationEventHandler_InitData {
    pub fn New(
        xMirrored: bool,
        yMirrored: bool,
        zMirrored: bool,
        xTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        yTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        zTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        transformMode: crate::GlobalNamespace::CompositeTransformMode,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        bool,
                        bool,
                        bool,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                        crate::GlobalNamespace::CompositeTransformMode,
                    ), (), (), 7usize>(".ctor")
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
                    xMirrored,
                    yMirrored,
                    zMirrored,
                    xTransform,
                    yTransform,
                    zTransform,
                    transformMode,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        xMirrored: bool,
        yMirrored: bool,
        zMirrored: bool,
        xTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        yTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        zTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        transformMode: crate::GlobalNamespace::CompositeTransformMode,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            bool,
                            bool,
                            bool,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            crate::GlobalNamespace::CompositeTransformMode,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    xMirrored,
                    yMirrored,
                    zMirrored,
                    xTransform,
                    yTransform,
                    zTransform,
                    transformMode,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LightRotationEventHandler+InitData")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightRotationEventHandler_InitData
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LightRotationEventHandler+InitData")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LightRotationEventHandler_InitData
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
