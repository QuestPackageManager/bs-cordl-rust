#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontAssetUtilities")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FontAssetUtilities {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontAssetUtilities")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::TextCore::Text::FontAssetUtilities {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.TextCore.Text";
    const CLASS_NAME: &'static str = "FontAssetUtilities";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.TextCore.Text",
                "FontAssetUtilities",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.TextCore.Text", "FontAssetUtilities"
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
#[cfg(feature = "UnityEngine+TextCore+Text+FontAssetUtilities")]
impl std::ops::Deref for crate::UnityEngine::TextCore::Text::FontAssetUtilities {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+TextCore+Text+FontAssetUtilities")]
impl std::ops::DerefMut for crate::UnityEngine::TextCore::Text::FontAssetUtilities {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+TextCore+Text+FontAssetUtilities")]
impl crate::UnityEngine::TextCore::Text::FontAssetUtilities {
    pub fn GetCharacterFromFontAsset(
        unicode: u32,
        sourceFontAsset: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        includeFallbacks: bool,
        fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
        fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
        isAlternativeTypeface: quest_hook::libil2cpp::ByRefMut<bool>,
        populateLigatures: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::TextCore::Text::FontAsset,
                                >,
                                bool,
                                crate::UnityEngine::TextCore::Text::FontStyles,
                                crate::UnityEngine::TextCore::Text::TextFontWeight,
                                quest_hook::libil2cpp::ByRefMut<bool>,
                                bool,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::Character,
                            >,
                            7usize,
                        >("GetCharacterFromFontAsset")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCharacterFromFontAsset", 7usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    unicode,
                    sourceFontAsset,
                    includeFallbacks,
                    fontStyle,
                    fontWeight,
                    isAlternativeTypeface,
                    populateLigatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetCharacterFromFontAsset_Internal(
        unicode: u32,
        sourceFontAsset: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        includeFallbacks: bool,
        fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
        fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
        isAlternativeTypeface: quest_hook::libil2cpp::ByRefMut<bool>,
        populateLigatures: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::TextCore::Text::FontAsset,
                                >,
                                bool,
                                crate::UnityEngine::TextCore::Text::FontStyles,
                                crate::UnityEngine::TextCore::Text::TextFontWeight,
                                quest_hook::libil2cpp::ByRefMut<bool>,
                                bool,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::Character,
                            >,
                            7usize,
                        >("GetCharacterFromFontAsset_Internal")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCharacterFromFontAsset_Internal", 7usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    unicode,
                    sourceFontAsset,
                    includeFallbacks,
                    fontStyle,
                    fontWeight,
                    isAlternativeTypeface,
                    populateLigatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetCharacterFromFontAssetsInternal_FontAsset_List_1_List_1__cordl_bool_FontStyles_TextFontWeight_ByRefMut__cordl_bool0(
        unicode: u32,
        sourceFontAsset: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        fontAssets: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            >,
        >,
        OSFallbackList: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            >,
        >,
        includeFallbacks: bool,
        fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
        fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
        isAlternativeTypeface: quest_hook::libil2cpp::ByRefMut<bool>,
        populateLigatures: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::TextCore::Text::FontAsset,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        quest_hook::libil2cpp::Gc<
                                            crate::UnityEngine::TextCore::Text::FontAsset,
                                        >,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        quest_hook::libil2cpp::Gc<
                                            crate::UnityEngine::TextCore::Text::FontAsset,
                                        >,
                                    >,
                                >,
                                bool,
                                crate::UnityEngine::TextCore::Text::FontStyles,
                                crate::UnityEngine::TextCore::Text::TextFontWeight,
                                quest_hook::libil2cpp::ByRefMut<bool>,
                                bool,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::Character,
                            >,
                            9usize,
                        >("GetCharacterFromFontAssetsInternal")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCharacterFromFontAssetsInternal", 9usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    unicode,
                    sourceFontAsset,
                    fontAssets,
                    OSFallbackList,
                    includeFallbacks,
                    fontStyle,
                    fontWeight,
                    isAlternativeTypeface,
                    populateLigatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetCharacterFromFontAssetsInternal_List_1__cordl_bool_FontStyles_TextFontWeight_ByRefMut__cordl_bool1(
        unicode: u32,
        fontAssets: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            >,
        >,
        includeFallbacks: bool,
        fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
        fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
        isAlternativeTypeface: quest_hook::libil2cpp::ByRefMut<bool>,
        populateLigatures: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        quest_hook::libil2cpp::Gc<
                                            crate::UnityEngine::TextCore::Text::FontAsset,
                                        >,
                                    >,
                                >,
                                bool,
                                crate::UnityEngine::TextCore::Text::FontStyles,
                                crate::UnityEngine::TextCore::Text::TextFontWeight,
                                quest_hook::libil2cpp::ByRefMut<bool>,
                                bool,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::Character,
                            >,
                            7usize,
                        >("GetCharacterFromFontAssetsInternal")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCharacterFromFontAssetsInternal", 7usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::Character> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    unicode,
                    fontAssets,
                    includeFallbacks,
                    fontStyle,
                    fontWeight,
                    isAlternativeTypeface,
                    populateLigatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetCodePoint_Il2CppArray1(
        codesPoints: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u32>>,
        index: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<u32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u32>>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                        ), (), u32, 2usize>("GetCodePoint")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetCodePoint",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u32 =
            unsafe { cordl_method_info.invoke_unchecked((), (codesPoints, index))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetCodePoint_Il2CppString0(
        text: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        index: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<u32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                        ), (), u32, 2usize>("GetCodePoint")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetCodePoint",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u32 = unsafe { cordl_method_info.invoke_unchecked((), (text, index))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetSpriteCharacterFromSpriteAsset(
        unicode: u32,
        spriteAsset: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>,
        includeFallbacks: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u32,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::SpriteAsset,
                            >,
                            bool,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::TextCore::Text::SpriteCharacter,
                        >, 3usize>("GetSpriteCharacterFromSpriteAsset")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetSpriteCharacterFromSpriteAsset",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::TextCore::Text::SpriteCharacter,
        > = unsafe {
            cordl_method_info.invoke_unchecked((), (unicode, spriteAsset, includeFallbacks))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetSpriteCharacterFromSpriteAsset_Internal(
        unicode: u32,
        spriteAsset: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>,
        includeFallbacks: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u32,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::SpriteAsset,
                            >,
                            bool,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::TextCore::Text::SpriteCharacter,
                        >, 3usize>(
                            "GetSpriteCharacterFromSpriteAsset_Internal"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetSpriteCharacterFromSpriteAsset_Internal",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::TextCore::Text::SpriteCharacter,
        > = unsafe {
            cordl_method_info.invoke_unchecked((), (unicode, spriteAsset, includeFallbacks))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetTextElementFromTextAssets(
        unicode: u32,
        sourceFontAsset: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        textAssets: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::TextAsset>,
            >,
        >,
        includeFallbacks: bool,
        fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
        fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
        isAlternativeTypeface: quest_hook::libil2cpp::ByRefMut<bool>,
        populateLigatures: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::TextElement>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::TextCore::Text::FontAsset,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Collections::Generic::List_1<
                                        quest_hook::libil2cpp::Gc<
                                            crate::UnityEngine::TextCore::Text::TextAsset,
                                        >,
                                    >,
                                >,
                                bool,
                                crate::UnityEngine::TextCore::Text::FontStyles,
                                crate::UnityEngine::TextCore::Text::TextFontWeight,
                                quest_hook::libil2cpp::ByRefMut<bool>,
                                bool,
                            ), (), quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::TextElement,
                            >, 8usize>("GetTextElementFromTextAssets")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "GetTextElementFromTextAssets",
                                    8usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::TextCore::Text::TextElement,
        > = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    unicode,
                    sourceFontAsset,
                    textAssets,
                    includeFallbacks,
                    fontStyle,
                    fontWeight,
                    isAlternativeTypeface,
                    populateLigatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontAssetUtilities")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::TextCore::Text::FontAssetUtilities
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontAssetUtilities")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::TextCore::Text::FontAssetUtilities
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
