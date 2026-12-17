#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIToolkitConverters")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct UIToolkitConverters {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIToolkitConverters")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::UIElements::UIToolkitConverters {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "UIToolkitConverters";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements",
                "UIToolkitConverters",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements", "UIToolkitConverters"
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
#[cfg(feature = "UnityEngine+UIElements+UIToolkitConverters")]
impl std::ops::Deref for crate::UnityEngine::UIElements::UIToolkitConverters {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UIToolkitConverters")]
impl std::ops::DerefMut for crate::UnityEngine::UIElements::UIToolkitConverters {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UIToolkitConverters")]
impl crate::UnityEngine::UIElements::UIToolkitConverters {
    pub fn ConvertAlignToStyleAlignEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Align>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Align,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Align,
                            >,
                            1usize,
                        >("ConvertAlignToStyleAlignEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertAlignToStyleAlignEnum", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Align,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertAlignToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Align,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertAlignToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertAlignToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundPositionToStyleBackgroundPosition(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::BackgroundPosition>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackgroundPosition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::BackgroundPosition,
                        >), (), crate::UnityEngine::UIElements::StyleBackgroundPosition, 1usize>(
                            "ConvertBackgroundPositionToStyleBackgroundPosition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundPositionToStyleBackgroundPosition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackgroundPosition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundPositionToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleBackgroundPosition,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackgroundPosition,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertBackgroundPositionToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundPositionToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundRepeatToStyleBackgroundRepeat(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::BackgroundRepeat>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackgroundRepeat> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::BackgroundRepeat,
                        >), (), crate::UnityEngine::UIElements::StyleBackgroundRepeat, 1usize>(
                            "ConvertBackgroundRepeatToStyleBackgroundRepeat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundRepeatToStyleBackgroundRepeat",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackgroundRepeat =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundRepeatToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleBackgroundRepeat,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackgroundRepeat,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertBackgroundRepeatToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundRepeatToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundSizeToStyleBackgroundSize(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackgroundSize> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::BackgroundSize,
                        >), (), crate::UnityEngine::UIElements::StyleBackgroundSize, 1usize>(
                            "ConvertBackgroundSizeToStyleBackgroundSize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundSizeToStyleBackgroundSize",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackgroundSize =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundSizeToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackgroundSize>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackgroundSize,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertBackgroundSizeToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundSizeToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundToStyleBackground(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Background>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackground> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::Background,
                        >), (), crate::UnityEngine::UIElements::StyleBackground, 1usize>(
                            "ConvertBackgroundToStyleBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundToStyleBackground",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackground =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertBackgroundToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackground>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackground,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertBackgroundToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertBackgroundToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertColor32ToStyleColor(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Color32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleColor> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Color32,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleColor,
                            1usize,
                        >("ConvertColor32ToStyleColor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertColor32ToStyleColor", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleColor =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertColorToStyleColor(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Color>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleColor> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Color>),
                            (),
                            crate::UnityEngine::UIElements::StyleColor,
                            1usize,
                        >("ConvertColorToStyleColor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertColorToStyleColor", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleColor =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertColorToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleColor>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleColor,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertColorToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertColorToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertCursorToStyleCursor(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Cursor>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleCursor> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Cursor,
                            >), (), crate::UnityEngine::UIElements::StyleCursor, 1usize>(
                                "ConvertCursorToStyleCursor",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertCursorToStyleCursor",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleCursor =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertCursorToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleCursor>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleCursor,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertCursorToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertCursorToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertDisplayStyleToStyleDisplayStyleEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::DisplayStyle>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::DisplayStyle>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::DisplayStyle,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::DisplayStyle,
                        >, 1usize>(
                            "ConvertDisplayStyleToStyleDisplayStyleEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertDisplayStyleToStyleDisplayStyleEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::DisplayStyle,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertDisplayStyleToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::DisplayStyle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::DisplayStyle,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertDisplayStyleToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertDisplayStyleToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertEasingFunctionListToStyleEasingFunctionList(
        value: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<
                crate::System::Collections::Generic::List_1<
                    crate::UnityEngine::UIElements::EasingFunction,
                >,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::EasingFunction>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::List_1<
                                    crate::UnityEngine::UIElements::EasingFunction,
                                >,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::EasingFunction,
                        >, 1usize>(
                            "ConvertEasingFunctionListToStyleEasingFunctionList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertEasingFunctionListToStyleEasingFunctionList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::EasingFunction,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertEasingFunctionListToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<
                crate::UnityEngine::UIElements::EasingFunction,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::EasingFunction,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertEasingFunctionListToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertEasingFunctionListToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertEditorTextRenderingModeToStyleEditorTextRenderingModeEnum(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::EditorTextRenderingMode,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::EditorTextRenderingMode,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::EditorTextRenderingMode,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::EditorTextRenderingMode,
                        >, 1usize>(
                            "ConvertEditorTextRenderingModeToStyleEditorTextRenderingModeEnum",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertEditorTextRenderingModeToStyleEditorTextRenderingModeEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::EditorTextRenderingMode,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertEditorTextRenderingModeToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::EditorTextRenderingMode,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::EditorTextRenderingMode,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertEditorTextRenderingModeToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertEditorTextRenderingModeToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFilterFunctionListToStyleFilterFunctionList(
        value: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<
                crate::System::Collections::Generic::List_1<
                    crate::UnityEngine::UIElements::FilterFunction,
                >,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::List_1<
                                    crate::UnityEngine::UIElements::FilterFunction,
                                >,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::FilterFunction,
                        >, 1usize>(
                            "ConvertFilterFunctionListToStyleFilterFunctionList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFilterFunctionListToStyleFilterFunctionList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::FilterFunction,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFilterFunctionListToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<
                crate::UnityEngine::UIElements::FilterFunction,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::FilterFunction,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertFilterFunctionListToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFilterFunctionListToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFlexDirectionToStyleFlexDirectionEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::FlexDirection>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::FlexDirection>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::FlexDirection,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::FlexDirection,
                        >, 1usize>(
                            "ConvertFlexDirectionToStyleFlexDirectionEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFlexDirectionToStyleFlexDirectionEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::FlexDirection,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFlexDirectionToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::FlexDirection,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::FlexDirection,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertFlexDirectionToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFlexDirectionToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFloatToStyleFloat(
        value: quest_hook::libil2cpp::ByRefMut<f32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFloat> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<f32>),
                            (),
                            crate::UnityEngine::UIElements::StyleFloat,
                            1usize,
                        >("ConvertFloatToStyleFloat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertFloatToStyleFloat", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFloat =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFloatToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleFloat>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleFloat,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertFloatToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFloatToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFloatToStyleLength(
        source: quest_hook::libil2cpp::ByRefMut<f32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleLength> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<f32>),
                            (),
                            crate::UnityEngine::UIElements::StyleLength,
                            1usize,
                        >("ConvertFloatToStyleLength")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertFloatToStyleLength", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleLength =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFloatToStyleRatio(
        sv: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleRatio>,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleRatio,
                        >), (), f32, 1usize>("ConvertFloatToStyleRatio")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFloatToStyleRatio",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (sv))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontAssetToStyleFontDefinition(
        source: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFontDefinition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::FontAsset,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleFontDefinition, 1usize>(
                            "ConvertFontAssetToStyleFontDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFontAssetToStyleFontDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFontDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontDefinitionToStyleFontDefinition(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::FontDefinition>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFontDefinition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::FontDefinition,
                        >), (), crate::UnityEngine::UIElements::StyleFontDefinition, 1usize>(
                            "ConvertFontDefinitionToStyleFontDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFontDefinitionToStyleFontDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFontDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontDefinitionToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleFontDefinition>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleFontDefinition,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertFontDefinitionToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFontDefinitionToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontStyleToStyleFontStyleEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::FontStyle>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::FontStyle>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::FontStyle,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::FontStyle,
                            >,
                            1usize,
                        >("ConvertFontStyleToStyleFontStyleEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertFontStyleToStyleFontStyleEnum", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::FontStyle,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontStyleToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::FontStyle>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::FontStyle,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertFontStyleToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFontStyleToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontToStyleFont(
        value: quest_hook::libil2cpp::ByRefMut<quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFont> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>,
                        >), (), crate::UnityEngine::UIElements::StyleFont, 1usize>(
                            "ConvertFontToStyleFont",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFontToStyleFont",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFont =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontToStyleFontDefinition(
        source: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFontDefinition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>,
                        >), (), crate::UnityEngine::UIElements::StyleFontDefinition, 1usize>(
                            "ConvertFontToStyleFontDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertFontToStyleFontDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFontDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertFontToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleFont>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleFont,
                            >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                                "ConvertFontToStyleKeyword",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertFontToStyleKeyword",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertIntToStyleFloat(
        source: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFloat> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<i32>),
                            (),
                            crate::UnityEngine::UIElements::StyleFloat,
                            1usize,
                        >("ConvertIntToStyleFloat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertIntToStyleFloat", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFloat =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertIntToStyleInt(
        value: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleInt> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<i32>),
                            (),
                            crate::UnityEngine::UIElements::StyleInt,
                            1usize,
                        >("ConvertIntToStyleInt")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertIntToStyleInt", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleInt =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertIntToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleInt>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleInt,
                            >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                                "ConvertIntToStyleKeyword",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertIntToStyleKeyword",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertIntToStyleLength(
        source: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleLength> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<i32>),
                            (),
                            crate::UnityEngine::UIElements::StyleLength,
                            1usize,
                        >("ConvertIntToStyleLength")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertIntToStyleLength", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleLength =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertJustifyToStyleJustifyEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Justify>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Justify>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Justify,
                            >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Justify,
                            >, 1usize>(
                                "ConvertJustifyToStyleJustifyEnum"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertJustifyToStyleJustifyEnum",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Justify,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertJustifyToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Justify>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Justify,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertJustifyToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertJustifyToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertLengthToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleLength>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleLength,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertLengthToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertLengthToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertLengthToStyleLength(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Length>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleLength> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Length,
                            >), (), crate::UnityEngine::UIElements::StyleLength, 1usize>(
                                "ConvertLengthToStyleLength",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertLengthToStyleLength",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleLength =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertMaterialDefinitionToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleMaterialDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleMaterialDefinition,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertMaterialDefinitionToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertMaterialDefinitionToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertMaterialDefinitionToStyleMaterialDefinition(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::MaterialDefinition>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleMaterialDefinition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::MaterialDefinition,
                        >), (), crate::UnityEngine::UIElements::StyleMaterialDefinition, 1usize>(
                            "ConvertMaterialDefinitionToStyleMaterialDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertMaterialDefinitionToStyleMaterialDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleMaterialDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertOverflowClipBoxToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::OverflowClipBox,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::OverflowClipBox,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertOverflowClipBoxToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertOverflowClipBoxToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertOverflowClipBoxToStyleOverflowClipBoxEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::OverflowClipBox>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::OverflowClipBox,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::OverflowClipBox,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::OverflowClipBox,
                        >, 1usize>(
                            "ConvertOverflowClipBoxToStyleOverflowClipBoxEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertOverflowClipBoxToStyleOverflowClipBoxEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::OverflowClipBox,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertOverflowInternalToOverflow(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::OverflowInternal>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Overflow> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::OverflowInternal,
                        >), (), crate::UnityEngine::UIElements::Overflow, 1usize>(
                            "ConvertOverflowInternalToOverflow",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertOverflowInternalToOverflow",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Overflow =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertOverflowInternalToStyleOverflow(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::OverflowInternal>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::OverflowInternal,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Overflow,
                        >, 1usize>("ConvertOverflowInternalToStyleOverflow")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertOverflowInternalToStyleOverflow",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Overflow,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertOverflowToOverflowInternal(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Overflow>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::OverflowInternal> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Overflow,
                            >), (), crate::UnityEngine::UIElements::OverflowInternal, 1usize>(
                                "ConvertOverflowToOverflowInternal",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertOverflowToOverflowInternal",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::OverflowInternal =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertOverflowToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Overflow,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertOverflowToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertOverflowToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertOverflowToStyleOverflowEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Overflow>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Overflow,
                            >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Overflow,
                            >, 1usize>(
                                "ConvertOverflowToStyleOverflowEnum"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertOverflowToStyleOverflowEnum",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Overflow,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertPositionToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Position>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Position,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertPositionToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertPositionToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertPositionToStylePositionEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Position>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Position>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Position,
                            >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Position,
                            >, 1usize>(
                                "ConvertPositionToStylePositionEnum"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertPositionToStylePositionEnum",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Position,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertRatioToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleRatio>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleRatio,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertRatioToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertRatioToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertRatioToStyleRatio(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Ratio>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleRatio> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Ratio,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleRatio,
                            1usize,
                        >("ConvertRatioToStyleRatio")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertRatioToStyleRatio", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleRatio =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertRenderTextureToStyleBackground(
        source: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackground> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                        >), (), crate::UnityEngine::UIElements::StyleBackground, 1usize>(
                            "ConvertRenderTextureToStyleBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertRenderTextureToStyleBackground",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackground =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertRotateToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleRotate>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleRotate,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertRotateToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertRotateToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertRotateToStyleRotate(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Rotate>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleRotate> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Rotate,
                            >), (), crate::UnityEngine::UIElements::StyleRotate, 1usize>(
                                "ConvertRotateToStyleRotate",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertRotateToStyleRotate",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleRotate =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertScaleToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleScale>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleScale,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertScaleToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertScaleToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertScaleToStyleScale(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Scale>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleScale> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Scale,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleScale,
                            1usize,
                        >("ConvertScaleToStyleScale")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertScaleToStyleScale", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleScale =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertSliceTypeToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::SliceType>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::SliceType,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertSliceTypeToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertSliceTypeToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertSliceTypeToStyleSliceTypeEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::SliceType>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::SliceType>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::SliceType,
                            >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::SliceType,
                            >, 1usize>(
                                "ConvertSliceTypeToStyleSliceTypeEnum"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertSliceTypeToStyleSliceTypeEnum",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::SliceType,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertSpriteToStyleBackground(
        source: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::Sprite>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackground> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Sprite>,
                        >), (), crate::UnityEngine::UIElements::StyleBackground, 1usize>(
                            "ConvertSpriteToStyleBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertSpriteToStyleBackground",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackground =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleAlignEnumToAlign(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Align> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Align,
                            >,
                        >), (), crate::UnityEngine::UIElements::Align, 1usize>(
                            "ConvertStyleAlignEnumToAlign",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleAlignEnumToAlign",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Align =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundPositionToBackgroundPosition(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleBackgroundPosition,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::BackgroundPosition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackgroundPosition,
                        >), (), crate::UnityEngine::UIElements::BackgroundPosition, 1usize>(
                            "ConvertStyleBackgroundPositionToBackgroundPosition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleBackgroundPositionToBackgroundPosition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::BackgroundPosition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundRepeatToBackgroundRepeat(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleBackgroundRepeat,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::BackgroundRepeat> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackgroundRepeat,
                        >), (), crate::UnityEngine::UIElements::BackgroundRepeat, 1usize>(
                            "ConvertStyleBackgroundRepeatToBackgroundRepeat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleBackgroundRepeatToBackgroundRepeat",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::BackgroundRepeat =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundSizeToBackgroundSize(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackgroundSize>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::BackgroundSize> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackgroundSize,
                        >), (), crate::UnityEngine::UIElements::BackgroundSize, 1usize>(
                            "ConvertStyleBackgroundSizeToBackgroundSize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleBackgroundSizeToBackgroundSize",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::BackgroundSize =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundToBackground(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackground>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Background> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackground,
                        >), (), crate::UnityEngine::UIElements::Background, 1usize>(
                            "ConvertStyleBackgroundToBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleBackgroundToBackground",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Background =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundToRenderTexture(
        source: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackground>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleBackground,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture>,
                            1usize,
                        >("ConvertStyleBackgroundToRenderTexture")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertStyleBackgroundToRenderTexture", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::RenderTexture> =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundToSprite(
        source: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackground>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Sprite>> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackground,
                        >), (), quest_hook::libil2cpp::Gc<crate::UnityEngine::Sprite>, 1usize>(
                            "ConvertStyleBackgroundToSprite",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleBackgroundToSprite",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Sprite> =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundToTexture2D(
        source: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackground>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleBackground,
                        >), (), quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>, 1usize>(
                            "ConvertStyleBackgroundToTexture2D",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleBackgroundToTexture2D",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D> =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleBackgroundToVectorImage(
        source: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleBackground>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VectorImage>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleBackground,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::UIElements::VectorImage,
                            >,
                            1usize,
                        >("ConvertStyleBackgroundToVectorImage")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertStyleBackgroundToVectorImage", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VectorImage> =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleColorToColor(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleColor>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Color> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleColor,
                        >), (), crate::UnityEngine::Color, 1usize>(
                            "ConvertStyleColorToColor"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleColorToColor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Color =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleColorToColor32(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleColor>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Color32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleColor,
                        >), (), crate::UnityEngine::Color32, 1usize>(
                            "ConvertStyleColorToColor32"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleColorToColor32",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Color32 =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleCursorToCursor(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleCursor>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Cursor> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleCursor,
                        >), (), crate::UnityEngine::UIElements::Cursor, 1usize>(
                            "ConvertStyleCursorToCursor",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleCursorToCursor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Cursor =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleDisplayStyleEnumToDisplayStyle(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::DisplayStyle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::DisplayStyle> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::DisplayStyle,
                            >,
                        >), (), crate::UnityEngine::UIElements::DisplayStyle, 1usize>(
                            "ConvertStyleDisplayStyleEnumToDisplayStyle",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleDisplayStyleEnumToDisplayStyle",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::DisplayStyle =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleEasingFunctionListToEasingFunctionList(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<
                crate::UnityEngine::UIElements::EasingFunction,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::UnityEngine::UIElements::EasingFunction,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::EasingFunction,
                            >,
                        >), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::List_1<
                                crate::UnityEngine::UIElements::EasingFunction,
                            >,
                        >, 1usize>(
                            "ConvertStyleEasingFunctionListToEasingFunctionList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleEasingFunctionListToEasingFunctionList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::UnityEngine::UIElements::EasingFunction,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleEditorTextRenderingModeEnumToEditorTextRenderingMode(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::EditorTextRenderingMode,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::EditorTextRenderingMode>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::EditorTextRenderingMode,
                            >,
                        >), (), crate::UnityEngine::UIElements::EditorTextRenderingMode, 1usize>(
                            "ConvertStyleEditorTextRenderingModeEnumToEditorTextRenderingMode",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleEditorTextRenderingModeEnumToEditorTextRenderingMode",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::EditorTextRenderingMode =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFilterFunctionListToFilterFunctionList(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<
                crate::UnityEngine::UIElements::FilterFunction,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::UnityEngine::UIElements::FilterFunction,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::FilterFunction,
                            >,
                        >), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::List_1<
                                crate::UnityEngine::UIElements::FilterFunction,
                            >,
                        >, 1usize>(
                            "ConvertStyleFilterFunctionListToFilterFunctionList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleFilterFunctionListToFilterFunctionList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::UnityEngine::UIElements::FilterFunction,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFlexDirectionEnumToFlexDirection(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::FlexDirection,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::FlexDirection> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::FlexDirection,
                            >,
                        >), (), crate::UnityEngine::UIElements::FlexDirection, 1usize>(
                            "ConvertStyleFlexDirectionEnumToFlexDirection",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleFlexDirectionEnumToFlexDirection",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::FlexDirection =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFloatToFloat(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleFloat>,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleFloat,
                        >), (), f32, 1usize>("ConvertStyleFloatToFloat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleFloatToFloat",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFloatToInt(
        source: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleFloat>,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleFloat,
                        >), (), i32, 1usize>("ConvertStyleFloatToInt")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleFloatToInt",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFontDefinitionToFont(
        source: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleFontDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleFontDefinition,
                        >), (), quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>, 1usize>(
                            "ConvertStyleFontDefinitionToFont",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleFontDefinitionToFont",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Font> =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFontDefinitionToFontAsset(
        source: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleFontDefinition,
        >,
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
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleFontDefinition,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::FontAsset,
                            >,
                            1usize,
                        >("ConvertStyleFontDefinitionToFontAsset")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertStyleFontDefinitionToFontAsset", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset> =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFontDefinitionToFontDefinition(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleFontDefinition>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::FontDefinition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleFontDefinition,
                        >), (), crate::UnityEngine::UIElements::FontDefinition, 1usize>(
                            "ConvertStyleFontDefinitionToFontDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleFontDefinitionToFontDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::FontDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFontStyleEnumToFontStyle(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::FontStyle>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::FontStyle> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::FontStyle,
                            >,
                        >), (), crate::UnityEngine::FontStyle, 1usize>(
                            "ConvertStyleFontStyleEnumToFontStyle",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleFontStyleEnumToFontStyle",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::FontStyle =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleFontToFont(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleFont>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleFont,
                            >), (), quest_hook::libil2cpp::Gc<crate::UnityEngine::Font>, 1usize>(
                                "ConvertStyleFontToFont",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertStyleFontToFont",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Font> =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleIntToInt(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleInt>,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleInt,
                            >), (), i32, 1usize>("ConvertStyleIntToInt")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertStyleIntToInt",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleJustifyEnumToJustify(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Justify>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Justify> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Justify,
                            >,
                        >), (), crate::UnityEngine::UIElements::Justify, 1usize>(
                            "ConvertStyleJustifyEnumToJustify",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleJustifyEnumToJustify",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Justify =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleAlignEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Align,
                        >, 1usize>("ConvertStyleKeywordToStyleAlignEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleAlignEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Align,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleBackground(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackground> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleBackground, 1usize>(
                            "ConvertStyleKeywordToStyleBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleBackground",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackground =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleBackgroundPosition(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackgroundPosition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleBackgroundPosition, 1usize>(
                            "ConvertStyleKeywordToStyleBackgroundPosition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleBackgroundPosition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackgroundPosition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleBackgroundRepeat(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackgroundRepeat> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleBackgroundRepeat, 1usize>(
                            "ConvertStyleKeywordToStyleBackgroundRepeat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleBackgroundRepeat",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackgroundRepeat =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleBackgroundSize(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackgroundSize> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleBackgroundSize, 1usize>(
                            "ConvertStyleKeywordToStyleBackgroundSize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleBackgroundSize",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackgroundSize =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleColor(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleColor> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleColor, 1usize>(
                            "ConvertStyleKeywordToStyleColor",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleColor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleColor =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleCursor(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleCursor> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleCursor, 1usize>(
                            "ConvertStyleKeywordToStyleCursor",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleCursor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleCursor =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleDisplayStyleEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::DisplayStyle>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::DisplayStyle,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleDisplayStyleEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleDisplayStyleEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::DisplayStyle,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleEasingFunctionList(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::EasingFunction>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::EasingFunction,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleEasingFunctionList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleEasingFunctionList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::EasingFunction,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleEditorTextRenderingModeEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::EditorTextRenderingMode,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::EditorTextRenderingMode,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleEditorTextRenderingModeEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleEditorTextRenderingModeEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::EditorTextRenderingMode,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleFilterFunctionList(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::FilterFunction,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleFilterFunctionList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleFilterFunctionList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::FilterFunction,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleFlexDirectionEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::FlexDirection>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::FlexDirection,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleFlexDirectionEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleFlexDirectionEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::FlexDirection,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleFloat(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFloat> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleFloat, 1usize>(
                            "ConvertStyleKeywordToStyleFloat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleFloat",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFloat =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleFont(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFont> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleFont, 1usize>(
                            "ConvertStyleKeywordToStyleFont",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleFont",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFont =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleFontDefinition(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleFontDefinition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleFontDefinition, 1usize>(
                            "ConvertStyleKeywordToStyleFontDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleFontDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleFontDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleFontStyleEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::FontStyle>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleKeyword,
                            >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::FontStyle,
                            >, 1usize>(
                                "ConvertStyleKeywordToStyleFontStyleEnum"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertStyleKeywordToStyleFontStyleEnum",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::FontStyle,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleInt(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleInt> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleInt, 1usize>(
                            "ConvertStyleKeywordToStyleInt",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleInt",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleInt =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleJustifyEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Justify>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Justify,
                        >, 1usize>("ConvertStyleKeywordToStyleJustifyEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleJustifyEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Justify,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleLength(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleLength> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleLength, 1usize>(
                            "ConvertStyleKeywordToStyleLength",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleLength",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleLength =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleMaterialDefinition(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleMaterialDefinition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleMaterialDefinition, 1usize>(
                            "ConvertStyleKeywordToStyleMaterialDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleMaterialDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleMaterialDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleOverflowClipBoxEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::OverflowClipBox,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::OverflowClipBox,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleOverflowClipBoxEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleOverflowClipBoxEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::OverflowClipBox,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleOverflowEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Overflow,
                        >, 1usize>("ConvertStyleKeywordToStyleOverflowEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleOverflowEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Overflow,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStylePositionEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Position>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Position,
                        >, 1usize>("ConvertStyleKeywordToStylePositionEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStylePositionEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Position,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleRatio(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleRatio> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleRatio, 1usize>(
                            "ConvertStyleKeywordToStyleRatio",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleRatio",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleRatio =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleRotate(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleRotate> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleRotate, 1usize>(
                            "ConvertStyleKeywordToStyleRotate",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleRotate",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleRotate =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleScale(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleScale> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleScale, 1usize>(
                            "ConvertStyleKeywordToStyleScale",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleScale",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleScale =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleSliceTypeEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::SliceType>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::SliceType,
                        >, 1usize>("ConvertStyleKeywordToStyleSliceTypeEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleSliceTypeEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::SliceType,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleStylePropertyNameList(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::StylePropertyName,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::StylePropertyName,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleStylePropertyNameList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleStylePropertyNameList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::StylePropertyName,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTextAnchorEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextAnchor>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::StyleKeyword,
                            >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::TextAnchor,
                            >, 1usize>(
                                "ConvertStyleKeywordToStyleTextAnchorEnum"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertStyleKeywordToStyleTextAnchorEnum",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::TextAnchor,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTextAutoSize(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTextAutoSize> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleTextAutoSize, 1usize>(
                            "ConvertStyleKeywordToStyleTextAutoSize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTextAutoSize",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTextAutoSize =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTextGeneratorTypeEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextGeneratorType>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::TextGeneratorType,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleTextGeneratorTypeEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTextGeneratorTypeEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::TextGeneratorType,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTextOverflowEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::TextOverflow>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::TextOverflow,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleTextOverflowEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTextOverflowEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::TextOverflow,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTextOverflowPositionEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::TextOverflowPosition,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::TextOverflowPosition,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleTextOverflowPositionEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTextOverflowPositionEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::TextOverflowPosition,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTextShadow(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTextShadow> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleTextShadow, 1usize>(
                            "ConvertStyleKeywordToStyleTextShadow",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTextShadow",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTextShadow =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTimeValueList(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::TimeValue,
                        >, 1usize>("ConvertStyleKeywordToStyleTimeValueList")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTimeValueList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::TimeValue,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTransformOrigin(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTransformOrigin> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleTransformOrigin, 1usize>(
                            "ConvertStyleKeywordToStyleTransformOrigin",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTransformOrigin",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTransformOrigin =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleTranslate(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTranslate> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleTranslate, 1usize>(
                            "ConvertStyleKeywordToStyleTranslate",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleTranslate",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTranslate =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleVisibilityEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Visibility>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Visibility,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleVisibilityEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleVisibilityEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Visibility,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleWhiteSpaceEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::WhiteSpace>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::WhiteSpace,
                        >, 1usize>(
                            "ConvertStyleKeywordToStyleWhiteSpaceEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleWhiteSpaceEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::WhiteSpace,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleKeywordToStyleWrapEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleKeyword>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Wrap>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleKeyword,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Wrap,
                        >, 1usize>("ConvertStyleKeywordToStyleWrapEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleKeywordToStyleWrapEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Wrap,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleLengthToFloat(
        source: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleLength>,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleLength,
                        >), (), f32, 1usize>("ConvertStyleLengthToFloat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleLengthToFloat",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleLengthToInt(
        source: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleLength>,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleLength,
                        >), (), i32, 1usize>("ConvertStyleLengthToInt")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleLengthToInt",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleLengthToLength(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleLength>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Length> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleLength,
                        >), (), crate::UnityEngine::UIElements::Length, 1usize>(
                            "ConvertStyleLengthToLength",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleLengthToLength",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Length =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleMaterialDefinitionToMaterialDefinition(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleMaterialDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::MaterialDefinition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleMaterialDefinition,
                        >), (), crate::UnityEngine::UIElements::MaterialDefinition, 1usize>(
                            "ConvertStyleMaterialDefinitionToMaterialDefinition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleMaterialDefinitionToMaterialDefinition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::MaterialDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleOverflowClipBoxEnumToOverflowClipBox(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::OverflowClipBox,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::OverflowClipBox> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::OverflowClipBox,
                            >,
                        >), (), crate::UnityEngine::UIElements::OverflowClipBox, 1usize>(
                            "ConvertStyleOverflowClipBoxEnumToOverflowClipBox",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleOverflowClipBoxEnumToOverflowClipBox",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::OverflowClipBox =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleOverflowEnumToOverflow(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Overflow> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Overflow,
                            >,
                        >), (), crate::UnityEngine::UIElements::Overflow, 1usize>(
                            "ConvertStyleOverflowEnumToOverflow",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleOverflowEnumToOverflow",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Overflow =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleOverflowToOverflowInternal(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::OverflowInternal> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Overflow,
                            >,
                        >), (), crate::UnityEngine::UIElements::OverflowInternal, 1usize>(
                            "ConvertStyleOverflowToOverflowInternal",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleOverflowToOverflowInternal",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::OverflowInternal =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStylePositionEnumToPosition(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Position>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Position> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Position,
                            >,
                        >), (), crate::UnityEngine::UIElements::Position, 1usize>(
                            "ConvertStylePositionEnumToPosition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStylePositionEnumToPosition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Position =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStylePropertyNameListToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<
                crate::UnityEngine::UIElements::StylePropertyName,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::StylePropertyName,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertStylePropertyNameListToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStylePropertyNameListToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStylePropertyNameListToStyleStylePropertyNameList(
        value: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<
                crate::System::Collections::Generic::List_1<
                    crate::UnityEngine::UIElements::StylePropertyName,
                >,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::StylePropertyName,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::List_1<
                                    crate::UnityEngine::UIElements::StylePropertyName,
                                >,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::StylePropertyName,
                        >, 1usize>(
                            "ConvertStylePropertyNameListToStyleStylePropertyNameList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStylePropertyNameListToStyleStylePropertyNameList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::StylePropertyName,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleRatioToFloat(
        v: quest_hook::libil2cpp::ByRefMut<f32>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleRatio> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<f32>),
                            (),
                            crate::UnityEngine::UIElements::StyleRatio,
                            1usize,
                        >("ConvertStyleRatioToFloat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertStyleRatioToFloat", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleRatio =
            unsafe { cordl_method_info.invoke_unchecked((), (v))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleRatioToRatio(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleRatio>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Ratio> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleRatio,
                        >), (), crate::UnityEngine::UIElements::Ratio, 1usize>(
                            "ConvertStyleRatioToRatio",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleRatioToRatio",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Ratio =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleRotateToRotate(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleRotate>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Rotate> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleRotate,
                        >), (), crate::UnityEngine::UIElements::Rotate, 1usize>(
                            "ConvertStyleRotateToRotate",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleRotateToRotate",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Rotate =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleScaleToScale(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleScale>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Scale> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleScale,
                        >), (), crate::UnityEngine::UIElements::Scale, 1usize>(
                            "ConvertStyleScaleToScale",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleScaleToScale",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Scale =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleSliceTypeEnumToSliceType(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::SliceType>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::SliceType> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::SliceType,
                            >,
                        >), (), crate::UnityEngine::UIElements::SliceType, 1usize>(
                            "ConvertStyleSliceTypeEnumToSliceType",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleSliceTypeEnumToSliceType",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::SliceType =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleStylePropertyNameListToStylePropertyNameList(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<
                crate::UnityEngine::UIElements::StylePropertyName,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::UnityEngine::UIElements::StylePropertyName,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::StylePropertyName,
                            >,
                        >), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::List_1<
                                crate::UnityEngine::UIElements::StylePropertyName,
                            >,
                        >, 1usize>(
                            "ConvertStyleStylePropertyNameListToStylePropertyNameList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleStylePropertyNameListToStylePropertyNameList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                crate::UnityEngine::UIElements::StylePropertyName,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTextAnchorEnumToTextAnchor(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextAnchor>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::TextAnchor> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::TextAnchor,
                            >,
                        >), (), crate::UnityEngine::TextAnchor, 1usize>(
                            "ConvertStyleTextAnchorEnumToTextAnchor",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTextAnchorEnumToTextAnchor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::TextAnchor =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTextAutoSizeToTextAutoSize(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleTextAutoSize>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::TextAutoSize> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTextAutoSize,
                        >), (), crate::UnityEngine::UIElements::TextAutoSize, 1usize>(
                            "ConvertStyleTextAutoSizeToTextAutoSize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTextAutoSizeToTextAutoSize",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::TextAutoSize =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTextGeneratorTypeEnumToTextGeneratorType(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextGeneratorType>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::TextGeneratorType> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::TextGeneratorType,
                            >,
                        >), (), crate::UnityEngine::TextGeneratorType, 1usize>(
                            "ConvertStyleTextGeneratorTypeEnumToTextGeneratorType",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTextGeneratorTypeEnumToTextGeneratorType",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::TextGeneratorType =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTextOverflowEnumToTextOverflow(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::TextOverflow,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::TextOverflow> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::TextOverflow,
                            >,
                        >), (), crate::UnityEngine::UIElements::TextOverflow, 1usize>(
                            "ConvertStyleTextOverflowEnumToTextOverflow",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTextOverflowEnumToTextOverflow",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::TextOverflow =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTextOverflowPositionEnumToTextOverflowPosition(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::TextOverflowPosition,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::TextOverflowPosition> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::TextOverflowPosition,
                            >,
                        >), (), crate::UnityEngine::UIElements::TextOverflowPosition, 1usize>(
                            "ConvertStyleTextOverflowPositionEnumToTextOverflowPosition",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTextOverflowPositionEnumToTextOverflowPosition",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::TextOverflowPosition =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTextShadowToTextShadow(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleTextShadow>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::TextShadow> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTextShadow,
                        >), (), crate::UnityEngine::UIElements::TextShadow, 1usize>(
                            "ConvertStyleTextShadowToTextShadow",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTextShadowToTextShadow",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::TextShadow =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTimeValueListToTimeValueList(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue>,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::TimeValue,
                            >,
                        >), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::List_1<
                                crate::UnityEngine::UIElements::TimeValue,
                            >,
                        >, 1usize>(
                            "ConvertStyleTimeValueListToTimeValueList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTimeValueListToTimeValueList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTransformOriginToTransformOrigin(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleTransformOrigin,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::TransformOrigin> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTransformOrigin,
                        >), (), crate::UnityEngine::UIElements::TransformOrigin, 1usize>(
                            "ConvertStyleTransformOriginToTransformOrigin",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTransformOriginToTransformOrigin",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::TransformOrigin =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleTranslateToTranslate(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleTranslate>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Translate> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTranslate,
                        >), (), crate::UnityEngine::UIElements::Translate, 1usize>(
                            "ConvertStyleTranslateToTranslate",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleTranslateToTranslate",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Translate =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleVisibilityEnumToVisibility(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Visibility>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Visibility> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Visibility,
                            >,
                        >), (), crate::UnityEngine::UIElements::Visibility, 1usize>(
                            "ConvertStyleVisibilityEnumToVisibility",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleVisibilityEnumToVisibility",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Visibility =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleWhiteSpaceEnumToWhiteSpace(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::WhiteSpace>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::WhiteSpace> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::WhiteSpace,
                            >,
                        >), (), crate::UnityEngine::UIElements::WhiteSpace, 1usize>(
                            "ConvertStyleWhiteSpaceEnumToWhiteSpace",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleWhiteSpaceEnumToWhiteSpace",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::WhiteSpace =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertStyleWrapEnumToWrap(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Wrap>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::Wrap> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Wrap,
                            >,
                        >), (), crate::UnityEngine::UIElements::Wrap, 1usize>(
                            "ConvertStyleWrapEnumToWrap",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertStyleWrapEnumToWrap",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::Wrap =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextAnchorToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextAnchor>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::TextAnchor,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTextAnchorToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextAnchorToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextAnchorToStyleTextAnchorEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::TextAnchor>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextAnchor>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::TextAnchor,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::TextAnchor,
                            >,
                            1usize,
                        >("ConvertTextAnchorToStyleTextAnchorEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertTextAnchorToStyleTextAnchorEnum", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::TextAnchor,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextAutoSizeToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleTextAutoSize>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTextAutoSize,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTextAutoSizeToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextAutoSizeToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextAutoSizeToStyleTextAutoSize(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::TextAutoSize>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTextAutoSize> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::TextAutoSize,
                        >), (), crate::UnityEngine::UIElements::StyleTextAutoSize, 1usize>(
                            "ConvertTextAutoSizeToStyleTextAutoSize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextAutoSizeToStyleTextAutoSize",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTextAutoSize =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextGeneratorTypeToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextGeneratorType>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::TextGeneratorType,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTextGeneratorTypeToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextGeneratorTypeToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextGeneratorTypeToStyleTextGeneratorTypeEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::TextGeneratorType>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextGeneratorType>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::TextGeneratorType,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::TextGeneratorType,
                            >,
                            1usize,
                        >("ConvertTextGeneratorTypeToStyleTextGeneratorTypeEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertTextGeneratorTypeToStyleTextGeneratorTypeEnum",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::TextGeneratorType,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextOverflowPositionToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::TextOverflowPosition,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::TextOverflowPosition,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTextOverflowPositionToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextOverflowPositionToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextOverflowPositionToStyleTextOverflowPositionEnum(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::TextOverflowPosition,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::TextOverflowPosition,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::TextOverflowPosition,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::TextOverflowPosition,
                        >, 1usize>(
                            "ConvertTextOverflowPositionToStyleTextOverflowPositionEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextOverflowPositionToStyleTextOverflowPositionEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::TextOverflowPosition,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextOverflowToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<
                crate::UnityEngine::UIElements::TextOverflow,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::TextOverflow,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTextOverflowToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextOverflowToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextOverflowToStyleTextOverflowEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::TextOverflow>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::TextOverflow>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::TextOverflow,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::TextOverflow,
                        >, 1usize>(
                            "ConvertTextOverflowToStyleTextOverflowEnum"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextOverflowToStyleTextOverflowEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::TextOverflow,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextShadowToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleTextShadow>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTextShadow,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTextShadowToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextShadowToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTextShadowToStyleTextShadow(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::TextShadow>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTextShadow> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::TextShadow,
                        >), (), crate::UnityEngine::UIElements::StyleTextShadow, 1usize>(
                            "ConvertTextShadowToStyleTextShadow",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTextShadowToStyleTextShadow",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTextShadow =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTexture2DToStyleBackground(
        source: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackground> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>,
                        >), (), crate::UnityEngine::UIElements::StyleBackground, 1usize>(
                            "ConvertTexture2DToStyleBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTexture2DToStyleBackground",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackground =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTimeValueListToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleList_1<
                                crate::UnityEngine::UIElements::TimeValue,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTimeValueListToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTimeValueListToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTimeValueListToStyleTimeValueList(
        value: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<
                crate::System::Collections::Generic::List_1<
                    crate::UnityEngine::UIElements::TimeValue,
                >,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::List_1<
                                    crate::UnityEngine::UIElements::TimeValue,
                                >,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleList_1<
                            crate::UnityEngine::UIElements::TimeValue,
                        >, 1usize>(
                            "ConvertTimeValueListToStyleTimeValueList"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTimeValueListToStyleTimeValueList",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleList_1<
            crate::UnityEngine::UIElements::TimeValue,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTransformOriginToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleTransformOrigin,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTransformOrigin,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTransformOriginToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTransformOriginToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTransformOriginToStyleTransformOrigin(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTransformOrigin> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::TransformOrigin,
                        >), (), crate::UnityEngine::UIElements::StyleTransformOrigin, 1usize>(
                            "ConvertTransformOriginToStyleTransformOrigin",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTransformOriginToStyleTransformOrigin",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTransformOrigin =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTranslateToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::StyleTranslate>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleTranslate,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertTranslateToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertTranslateToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertTranslateToStyleTranslate(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Translate>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleTranslate> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Translate,
                            >), (), crate::UnityEngine::UIElements::StyleTranslate, 1usize>(
                                "ConvertTranslateToStyleTranslate",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertTranslateToStyleTranslate",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleTranslate =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertVectorImageToStyleBackground(
        source: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VectorImage>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleBackground> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::VectorImage>,
                        >), (), crate::UnityEngine::UIElements::StyleBackground, 1usize>(
                            "ConvertVectorImageToStyleBackground",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertVectorImageToStyleBackground",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleBackground =
            unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertVisibilityToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Visibility>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Visibility,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertVisibilityToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertVisibilityToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertVisibilityToStyleVisibilityEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Visibility>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Visibility>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::Visibility,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::Visibility,
                        >, 1usize>("ConvertVisibilityToStyleVisibilityEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertVisibilityToStyleVisibilityEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Visibility,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertWhiteSpaceToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::WhiteSpace>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::WhiteSpace,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertWhiteSpaceToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertWhiteSpaceToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertWhiteSpaceToStyleWhiteSpaceEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::WhiteSpace>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::WhiteSpace>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::WhiteSpace,
                        >), (), crate::UnityEngine::UIElements::StyleEnum_1<
                            crate::UnityEngine::UIElements::WhiteSpace,
                        >, 1usize>("ConvertWhiteSpaceToStyleWhiteSpaceEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertWhiteSpaceToStyleWhiteSpaceEnum",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::WhiteSpace,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertWrapToStyleKeyword(
        value: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Wrap>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::UIElements::StyleKeyword> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Wrap,
                            >,
                        >), (), crate::UnityEngine::UIElements::StyleKeyword, 1usize>(
                            "ConvertWrapToStyleKeyword",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ConvertWrapToStyleKeyword",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleKeyword =
            unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertWrapToStyleWrapEnum(
        value: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::UIElements::Wrap>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Wrap>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::UIElements::Wrap,
                            >),
                            (),
                            crate::UnityEngine::UIElements::StyleEnum_1<
                                crate::UnityEngine::UIElements::Wrap,
                            >,
                            1usize,
                        >("ConvertWrapToStyleWrapEnum")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertWrapToStyleWrapEnum", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::UIElements::StyleEnum_1<
            crate::UnityEngine::UIElements::Wrap,
        > = unsafe { cordl_method_info.invoke_unchecked((), (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn Register() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "Register",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Register",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn RegisterAdditionalConverters(
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "RegisterAdditionalConverters",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RegisterAdditionalConverters",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn RegisterBuiltInStyleConverters(
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "RegisterBuiltInStyleConverters",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RegisterBuiltInStyleConverters",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIToolkitConverters")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::UIToolkitConverters
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIToolkitConverters")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::UIToolkitConverters
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
