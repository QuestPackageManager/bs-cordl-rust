#[cfg(feature = "cordl_class_UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IPerFrameHistoryAccessTracker {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "IPerFrameHistoryAccessTracker";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "IPerFrameHistoryAccessTracker",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "IPerFrameHistoryAccessTracker"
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
#[cfg(feature = "UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
impl std::ops::Deref for crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
impl crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker {
    pub fn RequestAccess<Type>(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        Type: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "RequestAccess"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method
            .make_generic::<(Type)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic method {}: {e:?}",
                    "RequestAccess"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic method instantiation returned no method for {}",
                    "RequestAccess"
                )
            });
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
