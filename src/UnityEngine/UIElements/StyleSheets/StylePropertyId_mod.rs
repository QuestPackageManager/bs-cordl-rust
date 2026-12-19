#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyId")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum StylePropertyId {
    #[cfg_attr(feature = "derive_Default", default)]
    AlignContent = 131072i32,
    AlignItems = 131073i32,
    AlignSelf = 131074i32,
    All = 262144i32,
    AspectRatio = 131075i32,
    BackgroundColor = 458752i32,
    BackgroundImage = 458753i32,
    BackgroundPosition = 262145i32,
    BackgroundPositionX = 458754i32,
    BackgroundPositionY = 458755i32,
    BackgroundRepeat = 458756i32,
    BackgroundSize = 458757i32,
    BorderBottomColor = 458758i32,
    BorderBottomLeftRadius = 458759i32,
    BorderBottomRightRadius = 458760i32,
    BorderBottomWidth = 131076i32,
    BorderColor = 262146i32,
    BorderLeftColor = 458761i32,
    BorderLeftWidth = 131077i32,
    BorderRadius = 262147i32,
    BorderRightColor = 458762i32,
    BorderRightWidth = 131078i32,
    BorderTopColor = 458763i32,
    BorderTopLeftRadius = 458764i32,
    BorderTopRightRadius = 458765i32,
    BorderTopWidth = 131079i32,
    BorderWidth = 262148i32,
    Bottom = 131080i32,
    Color = 65536i32,
    Cursor = 196608i32,
    Custom = -1i32,
    Display = 131081i32,
    Filter = 458766i32,
    Flex = 262149i32,
    FlexBasis = 131082i32,
    FlexDirection = 131083i32,
    FlexGrow = 131084i32,
    FlexShrink = 131085i32,
    FlexWrap = 131086i32,
    FontSize = 65537i32,
    Height = 131087i32,
    JustifyContent = 131088i32,
    Left = 131089i32,
    LetterSpacing = 65538i32,
    Margin = 262150i32,
    MarginBottom = 131090i32,
    MarginLeft = 131091i32,
    MarginRight = 131092i32,
    MarginTop = 131093i32,
    MaxHeight = 131094i32,
    MaxWidth = 131095i32,
    MinHeight = 131096i32,
    MinWidth = 131097i32,
    Opacity = 458767i32,
    Overflow = 458768i32,
    Padding = 262151i32,
    PaddingBottom = 131098i32,
    PaddingLeft = 131099i32,
    PaddingRight = 131100i32,
    PaddingTop = 131101i32,
    Position = 131102i32,
    Right = 131103i32,
    Rotate = 327680i32,
    Scale = 327681i32,
    TextOverflow = 196609i32,
    TextShadow = 65539i32,
    Top = 131104i32,
    TransformOrigin = 327682i32,
    Transition = 262152i32,
    TransitionDelay = 393216i32,
    TransitionDuration = 393217i32,
    TransitionProperty = 393218i32,
    TransitionTimingFunction = 393219i32,
    Translate = 327683i32,
    UnityBackgroundImageTintColor = 196610i32,
    UnityBackgroundScaleMode = 262153i32,
    UnityEditorTextRenderingMode = 65540i32,
    UnityFont = 65541i32,
    UnityFontDefinition = 65542i32,
    UnityFontStyleAndWeight = 65543i32,
    UnityMaterial = 65544i32,
    UnityOverflowClipBox = 196611i32,
    UnityParagraphSpacing = 65545i32,
    UnitySliceBottom = 196612i32,
    UnitySliceLeft = 196613i32,
    UnitySliceRight = 196614i32,
    UnitySliceScale = 196615i32,
    UnitySliceTop = 196616i32,
    UnitySliceType = 196617i32,
    UnityTextAlign = 65546i32,
    UnityTextAutoSize = 65547i32,
    UnityTextGenerator = 65548i32,
    UnityTextOutline = 262154i32,
    UnityTextOutlineColor = 65549i32,
    UnityTextOutlineWidth = 65550i32,
    UnityTextOverflowPosition = 196618i32,
    Unknown = 0i32,
    Visibility = 65551i32,
    WhiteSpace = 65552i32,
    Width = 131105i32,
    WordSpacing = 65553i32,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyId")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::UIElements::StyleSheets::StylePropertyId
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements.StyleSheets";
    const CLASS_NAME: &'static str = "StylePropertyId";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements.StyleSheets",
                "StylePropertyId",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements.StyleSheets", "StylePropertyId"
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyId")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::UIElements::StyleSheets::StylePropertyId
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyId")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::UIElements::StyleSheets::StylePropertyId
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyId")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::UIElements::StyleSheets::StylePropertyId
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyId")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::UIElements::StyleSheets::StylePropertyId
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
