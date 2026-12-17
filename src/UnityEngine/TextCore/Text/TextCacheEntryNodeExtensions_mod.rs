#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct TextCacheEntryNodeExtensions {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::TextCore::Text::TextCacheEntryNodeExtensions
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.TextCore.Text";
    const CLASS_NAME: &'static str = "TextCacheEntryNodeExtensions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.TextCore.Text",
                "TextCacheEntryNodeExtensions",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.TextCore.Text", "TextCacheEntryNodeExtensions"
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
#[cfg(feature = "UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
impl std::ops::Deref for crate::UnityEngine::TextCore::Text::TextCacheEntryNodeExtensions {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
impl std::ops::DerefMut for crate::UnityEngine::TextCore::Text::TextCacheEntryNodeExtensions {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
impl crate::UnityEngine::TextCore::Text::TextCacheEntryNodeExtensions {
    pub fn SetTextHandle(
        node: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::LinkedListNode_1<
                crate::UnityEngine::TextCore::Text::TextCacheEntry,
            >,
        >,
        newTextHandle: quest_hook::libil2cpp::Gc<crate::UnityEngine::TextCore::Text::TextHandle>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::LinkedListNode_1<
                                    crate::UnityEngine::TextCore::Text::TextCacheEntry,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::TextCore::Text::TextHandle,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "SetTextHandle"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetTextHandle",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (node, newTextHandle))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetTime(
        node: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::LinkedListNode_1<
                crate::UnityEngine::TextCore::Text::TextCacheEntry,
            >,
        >,
        newTime: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::LinkedListNode_1<
                                    crate::UnityEngine::TextCore::Text::TextCacheEntry,
                                >,
                            >,
                            f32,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "SetTime"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetTime",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (node, newTime))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::TextCore::Text::TextCacheEntryNodeExtensions
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::TextCore::Text::TextCacheEntryNodeExtensions
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
