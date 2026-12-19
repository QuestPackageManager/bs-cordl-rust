#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct ChainBuilderStats {
    pub elementsAdded: u32,
    pub elementsRemoved: u32,
    pub recursiveClipUpdates: u32,
    pub recursiveClipUpdatesExpanded: u32,
    pub nonRecursiveClipUpdates: u32,
    pub recursiveTransformUpdates: u32,
    pub recursiveTransformUpdatesExpanded: u32,
    pub recursiveOpacityUpdates: u32,
    pub recursiveOpacityUpdatesExpanded: u32,
    pub opacityIdUpdates: u32,
    pub colorUpdates: u32,
    pub colorUpdatesExpanded: u32,
    pub recursiveVisualUpdates: u32,
    pub recursiveVisualUpdatesExpanded: u32,
    pub nonRecursiveVisualUpdates: u32,
    pub dirtyProcessed: u32,
    pub nudgeTransformed: u32,
    pub boneTransformed: u32,
    pub skipTransformed: u32,
    pub visualUpdateTransformed: u32,
    pub updatedMeshAllocations: u32,
    pub newMeshAllocations: u32,
    pub groupTransformElementsChanged: u32,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::UIElements::UIR::ChainBuilderStats {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements.UIR";
    const CLASS_NAME: &'static str = "ChainBuilderStats";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements.UIR",
                "ChainBuilderStats",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements.UIR", "ChainBuilderStats"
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::UIElements::UIR::ChainBuilderStats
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::UIElements::UIR::ChainBuilderStats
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::UIElements::UIR::ChainBuilderStats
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::UIElements::UIR::ChainBuilderStats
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::UIElements::UIR::ChainBuilderStats
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+UIElements+UIR+ChainBuilderStats")]
impl crate::UnityEngine::UIElements::UIR::ChainBuilderStats {}
