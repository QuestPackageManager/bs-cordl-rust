#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct TubeBloomPrePassLightCollisionEffectUpdater {
    __cordl_parent: crate::UnityEngine::MonoBehaviour,
    pub _numEffects: i32,
    pub _effects: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect>,
        >,
    >,
    pub _finalJobHandle: crate::Unity::Jobs::JobHandle,
    pub _hitPointRoots: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        >,
    >,
    pub _effectTransforms: crate::UnityEngine::Jobs::TransformAccessArray,
    pub _scalingTransforms: crate::UnityEngine::Jobs::TransformAccessArray,
    pub _hitPointTransforms: crate::UnityEngine::Jobs::TransformAccessArray,
    pub _effectData: crate::Unity::Collections::NativeArray_1<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData,
    >,
    pub _raycastCommands:
        crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastCommand>,
    pub _raycastResults: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastHit>,
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "TubeBloomPrePassLightCollisionEffectUpdater";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "TubeBloomPrePassLightCollisionEffectUpdater",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "TubeBloomPrePassLightCollisionEffectUpdater"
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
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater")]
impl std::ops::Deref for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater {
    type Target = crate::UnityEngine::MonoBehaviour;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater")]
impl std::ops::DerefMut for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater")]
impl crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater {
    pub const kInitialCapacity: i32 = 1024i32;
    pub const kTransformsPerRoot: i32 = 64i32;
    #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
    pub type EffectData =
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData;
    #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
    pub type ExtractScaleJob =
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob;
    #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
    pub type InitialiseRaycastsJob =
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob;
    #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
    pub type UpdateHitPointsJob =
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob;
    pub fn Add(
        &mut self,
        effect: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect,
                        >), (), quest_hook::libil2cpp::Void, 1usize>("Add")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Add",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (effect))? };
        Ok(__cordl_ret.into())
    }
    pub fn Awake(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Awake")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Awake",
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
    pub fn ExpandCapacity(
        &mut self,
        _cordl_size: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(i32), (), quest_hook::libil2cpp::Void, 1usize>(
                            "ExpandCapacity",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ExpandCapacity",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (_cordl_size))? };
        Ok(__cordl_ret.into())
    }
    pub fn LateUpdate(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("LateUpdate")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "LateUpdate",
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
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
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
    pub fn OnDestroy(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("OnDestroy")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "OnDestroy",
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
    pub fn Remove(
        &mut self,
        effect: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "Remove"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Remove",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (effect))? };
        Ok(__cordl_ret.into())
    }
    pub fn Update(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Update")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Update",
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
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct TubeBloomPrePassLightCollisionEffectUpdater_EffectData {
    pub environmentLayerMask: i32,
    pub showHit: bool,
    pub useScale: bool,
    pub hit: bool,
    pub length: f32,
    pub scale: crate::Unity::Mathematics::float3,
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "TubeBloomPrePassLightCollisionEffectUpdater/EffectData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "TubeBloomPrePassLightCollisionEffectUpdater/EffectData",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "TubeBloomPrePassLightCollisionEffectUpdater/EffectData"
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
impl crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData {}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob {
    pub effectData: crate::Unity::Collections::NativeArray_1<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData,
    >,
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "TubeBloomPrePassLightCollisionEffectUpdater/ExtractScaleJob";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "TubeBloomPrePassLightCollisionEffectUpdater/ExtractScaleJob",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "TubeBloomPrePassLightCollisionEffectUpdater/ExtractScaleJob"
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
impl crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob {
    pub fn Execute(
        &mut self,
        index: i32,
        transform: crate::UnityEngine::Jobs::TransformAccess,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (i32, crate::UnityEngine::Jobs::TransformAccess),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("Execute")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Execute", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (index, transform))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
impl AsRef<crate::UnityEngine::Jobs::IJobParallelForTransform>
    for quest_hook::libil2cpp::BoxedValue<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob,
    >
{
    fn as_ref(&self) -> &crate::UnityEngine::Jobs::IJobParallelForTransform {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
impl AsMut<crate::UnityEngine::Jobs::IJobParallelForTransform>
    for quest_hook::libil2cpp::BoxedValue<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob,
    >
{
    fn as_mut(&mut self) -> &mut crate::UnityEngine::Jobs::IJobParallelForTransform {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob {
    pub effectData: crate::Unity::Collections::NativeArray_1<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData,
    >,
    pub raycastCommands:
        crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastCommand>,
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str =
        "TubeBloomPrePassLightCollisionEffectUpdater/InitialiseRaycastsJob";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "TubeBloomPrePassLightCollisionEffectUpdater/InitialiseRaycastsJob",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "TubeBloomPrePassLightCollisionEffectUpdater/InitialiseRaycastsJob"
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
impl crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob {
    pub fn Execute(
        &mut self,
        index: i32,
        transform: crate::UnityEngine::Jobs::TransformAccess,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (i32, crate::UnityEngine::Jobs::TransformAccess),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("Execute")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Execute", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (index, transform))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
impl AsRef<crate::UnityEngine::Jobs::IJobParallelForTransform>
    for quest_hook::libil2cpp::BoxedValue<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob,
    >
{
    fn as_ref(&self) -> &crate::UnityEngine::Jobs::IJobParallelForTransform {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
impl AsMut<crate::UnityEngine::Jobs::IJobParallelForTransform>
    for quest_hook::libil2cpp::BoxedValue<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob,
    >
{
    fn as_mut(&mut self) -> &mut crate::UnityEngine::Jobs::IJobParallelForTransform {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob {
    pub effectData: crate::Unity::Collections::NativeArray_1<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData,
    >,
    pub raycastHits: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastHit>,
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str =
        "TubeBloomPrePassLightCollisionEffectUpdater/UpdateHitPointsJob";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "TubeBloomPrePassLightCollisionEffectUpdater/UpdateHitPointsJob",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "TubeBloomPrePassLightCollisionEffectUpdater/UpdateHitPointsJob"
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob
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
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
impl crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob {
    pub fn Execute(
        &mut self,
        index: i32,
        transform: crate::UnityEngine::Jobs::TransformAccess,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (i32, crate::UnityEngine::Jobs::TransformAccess),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("Execute")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Execute", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (index, transform))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
impl AsRef<crate::UnityEngine::Jobs::IJobParallelForTransform>
    for quest_hook::libil2cpp::BoxedValue<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob,
    >
{
    fn as_ref(&self) -> &crate::UnityEngine::Jobs::IJobParallelForTransform {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
impl AsMut<crate::UnityEngine::Jobs::IJobParallelForTransform>
    for quest_hook::libil2cpp::BoxedValue<
        crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob,
    >
{
    fn as_mut(&mut self) -> &mut crate::UnityEngine::Jobs::IJobParallelForTransform {
        unsafe { std::mem::transmute(self) }
    }
}
