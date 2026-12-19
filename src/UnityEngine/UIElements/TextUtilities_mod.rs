#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextUtilities")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct TextUtilities {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextUtilities")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::UIElements::TextUtilities {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "TextUtilities";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.UIElements", "TextUtilities")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.UIElements", "TextUtilities"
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
#[cfg(feature = "UnityEngine+UIElements+TextUtilities")]
impl std::ops::Deref for crate::UnityEngine::UIElements::TextUtilities {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+TextUtilities")]
impl std::ops::DerefMut for crate::UnityEngine::UIElements::TextUtilities {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+TextUtilities")]
impl crate::UnityEngine::UIElements::TextUtilities {
    pub fn GetFontAsset(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::FontAsset,
                            >,
                            1usize,
                        >("GetFontAsset")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetFontAsset", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset> =
            unsafe { cordl_method_info.invoke_unchecked((), (ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetTextCoreSettingsForElement(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
        ignoreColors: bool,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::UIR::TextCoreSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >,
                            bool,
                        ), (), crate::UnityEngine::UIElements::UIR::TextCoreSettings, 2usize>(
                            "GetTextCoreSettingsForElement",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetTextCoreSettingsForElement",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::UIR::TextCoreSettings =
            unsafe { cordl_method_info.invoke_unchecked((), (ve, ignoreColors))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetTextSettingsFrom(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::TextSettings>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >), (), quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::TextSettings,
                            >, 1usize>("GetTextSettingsFrom")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "GetTextSettingsFrom",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::TextCore::Text::TextSettings,
        > = unsafe { cordl_method_info.invoke_unchecked((), (ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsAdvancedTextEnabledForElement(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >), (), bool, 1usize>(
                                "IsAdvancedTextEnabledForElement"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "IsAdvancedTextEnabledForElement",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsAdvancedTextEnabledForPanel(
        panel: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::IPanel>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::IPanel,
                            >),
                            (),
                            bool,
                            1usize,
                        >("IsAdvancedTextEnabledForPanel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "IsAdvancedTextEnabledForPanel", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (panel))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsFontAssigned(
        ve: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VisualElement>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VisualElement,
                            >), (), bool, 1usize>("IsFontAssigned")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "IsFontAssigned",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (ve))? };
        Ok(__cordl_ret.into())
    }
    pub fn MeasureVisualElementTextSize_ByRef1(
        te: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::TextElement>,
        textToMeasure: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::TextCore::Text::RenderedText,
        >,
        width: f32,
        widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode,
        height: f32,
        heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode,
        fontsize: crate::System::Nullable_1<f32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::TextElement>,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::TextCore::Text::RenderedText,
                            >,
                            f32,
                            crate::UnityEngine::UIElements::VisualElement_MeasureMode,
                            f32,
                            crate::UnityEngine::UIElements::VisualElement_MeasureMode,
                            crate::System::Nullable_1<f32>,
                        ), (), crate::UnityEngine::Vector2, 7usize>(
                            "MeasureVisualElementTextSize"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MeasureVisualElementTextSize",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector2 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    te,
                    textToMeasure,
                    width,
                    widthMode,
                    height,
                    heightMode,
                    fontsize,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn MeasureVisualElementTextSize_Il2CppString0(
        te: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::TextElement>,
        textToMeasure: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        width: f32,
        widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode,
        height: f32,
        heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode,
        fontsize: crate::System::Nullable_1<f32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::TextElement>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            f32,
                            crate::UnityEngine::UIElements::VisualElement_MeasureMode,
                            f32,
                            crate::UnityEngine::UIElements::VisualElement_MeasureMode,
                            crate::System::Nullable_1<f32>,
                        ), (), crate::UnityEngine::Vector2, 7usize>(
                            "MeasureVisualElementTextSize"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "MeasureVisualElementTextSize",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector2 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    te,
                    textToMeasure,
                    width,
                    widthMode,
                    height,
                    heightMode,
                    fontsize,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PostProcessMeasuredSize(
        te: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::TextElement>,
        measuredSize: crate::UnityEngine::Vector2,
        width: f32,
        widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode,
        height: f32,
        heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode,
        pixelsPerPoint: f32,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::TextElement>,
                            crate::UnityEngine::Vector2,
                            f32,
                            crate::UnityEngine::UIElements::VisualElement_MeasureMode,
                            f32,
                            crate::UnityEngine::UIElements::VisualElement_MeasureMode,
                            f32,
                        ), (), crate::UnityEngine::Vector2, 7usize>(
                            "PostProcessMeasuredSize"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PostProcessMeasuredSize",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector2 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    te,
                    measuredSize,
                    width,
                    widthMode,
                    height,
                    heightMode,
                    pixelsPerPoint,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn toTextCore(
        textOverflow: crate::UnityEngine::UIElements::TextOverflow,
        overflow: crate::UnityEngine::UIElements::OverflowInternal,
        position: crate::UnityEngine::UIElements::TextOverflowPosition,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::TextCore::TextOverflow> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::UIElements::TextOverflow,
                            crate::UnityEngine::UIElements::OverflowInternal,
                            crate::UnityEngine::UIElements::TextOverflowPosition,
                        ), (), crate::UnityEngine::TextCore::TextOverflow, 3usize>(
                            "toTextCore"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "toTextCore",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::TextCore::TextOverflow =
            unsafe { cordl_method_info.invoke_unchecked((), (textOverflow, overflow, position))? };
        Ok(__cordl_ret.into())
    }
    pub fn toTextWrappingMode(
        whiteSpace: crate::UnityEngine::UIElements::WhiteSpace,
        isSingleLineInputField: bool,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::TextCore::Text::TextWrappingMode> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::UIElements::WhiteSpace, bool),
                            (),
                            crate::UnityEngine::TextCore::Text::TextWrappingMode,
                            2usize,
                        >("toTextWrappingMode")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "toTextWrappingMode", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::TextCore::Text::TextWrappingMode = unsafe {
            cordl_method_info.invoke_unchecked((), (whiteSpace, isSingleLineInputField))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextUtilities")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::UIElements::TextUtilities {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextUtilities")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::UIElements::TextUtilities {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
