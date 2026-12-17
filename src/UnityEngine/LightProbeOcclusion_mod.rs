#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct LightProbeOcclusion {
    pub m_ProbeOcclusionLightIndex:
        crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer,
    pub m_Occlusion: crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer,
    pub m_OcclusionMaskChannel:
        crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer,
}
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::LightProbeOcclusion {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine";
    const CLASS_NAME: &'static str = "LightProbeOcclusion";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine", "LightProbeOcclusion")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine", "LightProbeOcclusion"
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
unsafe impl quest_hook::libil2cpp::Argument for crate::UnityEngine::LightProbeOcclusion {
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::UnityEngine::LightProbeOcclusion {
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
unsafe impl quest_hook::libil2cpp::Returned for crate::UnityEngine::LightProbeOcclusion {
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
unsafe impl quest_hook::libil2cpp::Return for crate::UnityEngine::LightProbeOcclusion {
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
unsafe impl quest_hook::libil2cpp::ThisArgument for crate::UnityEngine::LightProbeOcclusion {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LightProbeOcclusion")]
impl crate::UnityEngine::LightProbeOcclusion {
    #[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer")]
    pub type _m_OcclusionMaskChannel_e__FixedBuffer =
        crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer;
    #[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
    pub type _m_Occlusion_e__FixedBuffer =
        crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer;
    #[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer")]
    pub type _m_ProbeOcclusionLightIndex_e__FixedBuffer =
        crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer;
}
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer {
    pub FixedElementField: i8,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine";
    const CLASS_NAME: &'static str = "LightProbeOcclusion/<m_OcclusionMaskChannel>e__FixedBuffer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine",
                "LightProbeOcclusion/<m_OcclusionMaskChannel>e__FixedBuffer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine", "LightProbeOcclusion/<m_OcclusionMaskChannel>e__FixedBuffer"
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer")]
impl crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer {}
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct LightProbeOcclusion__m_Occlusion_e__FixedBuffer {
    pub FixedElementField: f32,
}
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine";
    const CLASS_NAME: &'static str = "LightProbeOcclusion/<m_Occlusion>e__FixedBuffer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine",
                "LightProbeOcclusion/<m_Occlusion>e__FixedBuffer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine", "LightProbeOcclusion/<m_Occlusion>e__FixedBuffer"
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer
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
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
impl crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer {}
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer {
    pub FixedElementField: i32,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine";
    const CLASS_NAME: &'static str =
        "LightProbeOcclusion/<m_ProbeOcclusionLightIndex>e__FixedBuffer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine",
                "LightProbeOcclusion/<m_ProbeOcclusionLightIndex>e__FixedBuffer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine", "LightProbeOcclusion/<m_ProbeOcclusionLightIndex>e__FixedBuffer"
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer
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
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer")]
impl crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer {}
