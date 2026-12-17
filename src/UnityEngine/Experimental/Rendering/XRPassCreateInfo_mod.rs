#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct XRPassCreateInfo {
    pub renderTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
    pub renderTargetDesc: crate::UnityEngine::RenderTextureDescriptor,
    pub motionVectorRenderTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
    pub motionVectorRenderTargetDesc: crate::UnityEngine::RenderTextureDescriptor,
    pub cullingParameters: crate::UnityEngine::Rendering::ScriptableCullingParameters,
    pub occlusionMeshMaterial: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
    pub occlusionMeshScale: f32,
    pub renderTargetScaledWidth: i32,
    pub renderTargetScaledHeight: i32,
    pub foveatedRenderingInfo: crate::System::IntPtr,
    pub multipassId: i32,
    pub cullingPassId: i32,
    pub copyDepth: bool,
    pub hasMotionVectorPass: bool,
    pub spaceWarpRightHandedNDC: bool,
    pub isLastCameraPass: bool,
    pub xrSdkRenderPass: crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderPass,
}
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Experimental.Rendering";
    const CLASS_NAME: &'static str = "XRPassCreateInfo";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Experimental.Rendering",
                "XRPassCreateInfo",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Experimental.Rendering", "XRPassCreateInfo"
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
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo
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
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo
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
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo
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
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo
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
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+Experimental+Rendering+XRPassCreateInfo")]
impl crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo {}
