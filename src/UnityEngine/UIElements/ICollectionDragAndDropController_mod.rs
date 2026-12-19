#[cfg(feature = "cordl_class_UnityEngine+UIElements+ICollectionDragAndDropController")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct ICollectionDragAndDropController {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ICollectionDragAndDropController")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::UIElements::ICollectionDragAndDropController
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "ICollectionDragAndDropController";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements",
                "ICollectionDragAndDropController",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements", "ICollectionDragAndDropController"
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
#[cfg(feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
impl std::ops::Deref for crate::UnityEngine::UIElements::ICollectionDragAndDropController {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
impl std::ops::DerefMut for crate::UnityEngine::UIElements::ICollectionDragAndDropController {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
impl crate::UnityEngine::UIElements::ICollectionDragAndDropController {
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ICollectionDragAndDropController")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::ICollectionDragAndDropController
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ICollectionDragAndDropController")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::ICollectionDragAndDropController
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
impl
    AsRef<
        crate::UnityEngine::UIElements::IDragAndDropController_1<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>,
        >,
    > for crate::UnityEngine::UIElements::ICollectionDragAndDropController
{
    fn as_ref(
        &self,
    ) -> &crate::UnityEngine::UIElements::IDragAndDropController_1<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
impl
    AsMut<
        crate::UnityEngine::UIElements::IDragAndDropController_1<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>,
        >,
    > for crate::UnityEngine::UIElements::ICollectionDragAndDropController
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::UnityEngine::UIElements::IDragAndDropController_1<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
impl AsRef<crate::UnityEngine::UIElements::IReorderable>
    for crate::UnityEngine::UIElements::ICollectionDragAndDropController
{
    fn as_ref(&self) -> &crate::UnityEngine::UIElements::IReorderable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
impl AsMut<crate::UnityEngine::UIElements::IReorderable>
    for crate::UnityEngine::UIElements::ICollectionDragAndDropController
{
    fn as_mut(&mut self) -> &mut crate::UnityEngine::UIElements::IReorderable {
        unsafe { std::mem::transmute(self) }
    }
}
