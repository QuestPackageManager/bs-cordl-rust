#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct COpenVRContext {
    pub m_pVRSystem: crate::System::IntPtr,
    pub m_pVRChaperone: crate::System::IntPtr,
    pub m_pVRChaperoneSetup: crate::System::IntPtr,
    pub m_pVRCompositor: crate::System::IntPtr,
    pub m_pVROverlay: crate::System::IntPtr,
    pub m_pVRResources: crate::System::IntPtr,
    pub m_pVRRenderModels: crate::System::IntPtr,
    pub m_pVRExtendedDisplay: crate::System::IntPtr,
    pub m_pVRSettings: crate::System::IntPtr,
    pub m_pVRApplications: crate::System::IntPtr,
    pub m_pVRTrackedCamera: crate::System::IntPtr,
    pub m_pVRScreenshots: crate::System::IntPtr,
    pub m_pVRDriverManager: crate::System::IntPtr,
    pub m_pVRInput: crate::System::IntPtr,
    pub m_pVRIOBuffer: crate::System::IntPtr,
    pub m_pVRSpatialAnchors: crate::System::IntPtr,
}
#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
unsafe impl quest_hook::libil2cpp::Type for crate::OVR::OpenVR::COpenVRContext {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "OVR.OpenVR";
    const CLASS_NAME: &'static str = "COpenVRContext";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("OVR.OpenVR", "COpenVRContext")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "OVR.OpenVR", "COpenVRContext"))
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
#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
unsafe impl quest_hook::libil2cpp::Argument for crate::OVR::OpenVR::COpenVRContext {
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
#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::OVR::OpenVR::COpenVRContext {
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
#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
unsafe impl quest_hook::libil2cpp::Returned for crate::OVR::OpenVR::COpenVRContext {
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
#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
unsafe impl quest_hook::libil2cpp::Return for crate::OVR::OpenVR::COpenVRContext {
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
#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
unsafe impl quest_hook::libil2cpp::ThisArgument for crate::OVR::OpenVR::COpenVRContext {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "OVR+OpenVR+COpenVRContext")]
impl crate::OVR::OpenVR::COpenVRContext {}
