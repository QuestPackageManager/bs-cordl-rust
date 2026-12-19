#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct TextSpan {
    pub startIndex: i32,
    pub length: i32,
    pub fontAsset: crate::System::IntPtr,
    pub gradientAsset: crate::System::IntPtr,
    pub fontSize: i32,
    pub color: crate::UnityEngine::Color32,
    pub fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
    pub fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
    pub mspace: i32,
    pub mspaceUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
    pub cspace: i32,
    pub cspaceUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
    pub linkID: i32,
    pub alignment: crate::UnityEngine::TextCore::HorizontalAlignment,
    pub highlightColor: crate::UnityEngine::Color32,
    pub highlightPadding: crate::UnityEngine::Vector4,
    pub spriteMetrics: crate::UnityEngine::TextCore::GlyphMetrics,
    pub spriteID: crate::UnityEngine::EntityId,
    pub spriteTint: bool,
    pub spriteScale: i32,
    pub spriteColor: crate::UnityEngine::Color32,
    pub margin: i32,
    pub marginDirection: crate::UnityEngine::TextCore::MarginDirection,
    pub marginUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
    pub lineHeight: i32,
    pub lineHeightUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
    pub indent: i32,
    pub indentUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
    pub vOffset: i32,
    pub vOffsetUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
    pub subscriptNestingLevel: i8,
    pub superscriptNestingLevel: i8,
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::TextCore::TextSpan {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.TextCore";
    const CLASS_NAME: &'static str = "TextSpan";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.TextCore", "TextSpan")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "UnityEngine.TextCore", "TextSpan")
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
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
unsafe impl quest_hook::libil2cpp::Argument for crate::UnityEngine::TextCore::TextSpan {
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
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::UnityEngine::TextCore::TextSpan {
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
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
unsafe impl quest_hook::libil2cpp::Returned for crate::UnityEngine::TextCore::TextSpan {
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
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
unsafe impl quest_hook::libil2cpp::Return for crate::UnityEngine::TextCore::TextSpan {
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
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
unsafe impl quest_hook::libil2cpp::ThisArgument for crate::UnityEngine::TextCore::TextSpan {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+TextCore+TextSpan")]
impl crate::UnityEngine::TextCore::TextSpan {
    pub fn ToString(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = __cordl_declaring_class;
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 3u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 3u16, "ToString")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
