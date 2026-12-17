#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct VROverlayIntersectionMaskPrimitive_t {
    pub m_nPrimitiveType: crate::OVR::OpenVR::EVROverlayIntersectionMaskPrimitiveType,
    pub m_Primitive: crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_Data_t,
}
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "OVR.OpenVR";
    const CLASS_NAME: &'static str = "VROverlayIntersectionMaskPrimitive_t";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "OVR.OpenVR",
                "VROverlayIntersectionMaskPrimitive_t",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "OVR.OpenVR", "VROverlayIntersectionMaskPrimitive_t"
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
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t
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
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t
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
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t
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
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t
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
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
impl crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t {}
