#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct LayoutStyleData {
    pub Direction: crate::UnityEngine::UIElements::Layout::LayoutDirection,
    pub FlexDirection: crate::UnityEngine::UIElements::Layout::LayoutFlexDirection,
    pub JustifyContent: crate::UnityEngine::UIElements::Layout::LayoutJustify,
    pub AlignContent: crate::UnityEngine::UIElements::Layout::LayoutAlign,
    pub AlignItems: crate::UnityEngine::UIElements::Layout::LayoutAlign,
    pub AlignSelf: crate::UnityEngine::UIElements::Layout::LayoutAlign,
    pub PositionType: crate::UnityEngine::UIElements::Layout::LayoutPositionType,
    pub AspectRatio: f32,
    pub FlexWrap: crate::UnityEngine::UIElements::Layout::LayoutWrap,
    pub Overflow: crate::UnityEngine::UIElements::Layout::LayoutOverflow,
    pub Display: crate::UnityEngine::UIElements::Layout::LayoutDisplay,
    pub FlexGrow: f32,
    pub FlexShrink: f32,
    pub FlexBasis: crate::UnityEngine::UIElements::Layout::LayoutValue,
    pub border: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<
        crate::UnityEngine::UIElements::Layout::LayoutValue,
    >,
    pub position: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<
        crate::UnityEngine::UIElements::Layout::LayoutValue,
    >,
    pub margin: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<
        crate::UnityEngine::UIElements::Layout::LayoutValue,
    >,
    pub padding: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<
        crate::UnityEngine::UIElements::Layout::LayoutValue,
    >,
    pub maxDimensions: crate::UnityEngine::UIElements::Layout::FixedBuffer2_1<
        crate::UnityEngine::UIElements::Layout::LayoutValue,
    >,
    pub minDimensions: crate::UnityEngine::UIElements::Layout::FixedBuffer2_1<
        crate::UnityEngine::UIElements::Layout::LayoutValue,
    >,
    pub dimensions: crate::UnityEngine::UIElements::Layout::FixedBuffer2_1<
        crate::UnityEngine::UIElements::Layout::LayoutValue,
    >,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::UIElements::Layout::LayoutStyleData
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements.Layout";
    const CLASS_NAME: &'static str = "LayoutStyleData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements.Layout",
                "LayoutStyleData",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements.Layout", "LayoutStyleData"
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::UIElements::Layout::LayoutStyleData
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::UIElements::Layout::LayoutStyleData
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::UIElements::Layout::LayoutStyleData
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::UIElements::Layout::LayoutStyleData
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::UIElements::Layout::LayoutStyleData
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+UIElements+Layout+LayoutStyleData")]
impl crate::UnityEngine::UIElements::Layout::LayoutStyleData {}
