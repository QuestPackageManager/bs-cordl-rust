#[cfg(feature = "cordl_class_System+Resources+IResourceGroveler")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IResourceGroveler {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_System+Resources+IResourceGroveler")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::Resources::IResourceGroveler {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Resources";
    const CLASS_NAME: &'static str = "IResourceGroveler";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System.Resources", "IResourceGroveler")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "System.Resources", "IResourceGroveler"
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
#[cfg(feature = "System+Resources+IResourceGroveler")]
impl std::ops::Deref for crate::System::Resources::IResourceGroveler {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Resources+IResourceGroveler")]
impl std::ops::DerefMut for crate::System::Resources::IResourceGroveler {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Resources+IResourceGroveler")]
impl crate::System::Resources::IResourceGroveler {
    pub fn GrovelForResourceSet(
        &mut self,
        culture: quest_hook::libil2cpp::Gc<crate::System::Globalization::CultureInfo>,
        localResourceSets: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::Dictionary_2<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                quest_hook::libil2cpp::Gc<crate::System::Resources::ResourceSet>,
            >,
        >,
        tryParents: bool,
        createIfNotExists: bool,
        stackMark: quest_hook::libil2cpp::ByRefMut<crate::System::Threading::StackCrawlMark>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Resources::ResourceSet>,
    > {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "GrovelForResourceSet"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Resources::ResourceSet> = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    culture,
                    localResourceSets,
                    tryParents,
                    createIfNotExists,
                    stackMark,
                ),
            )?
        };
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
#[cfg(feature = "cordl_class_System+Resources+IResourceGroveler")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::System::Resources::IResourceGroveler {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Resources+IResourceGroveler")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::System::Resources::IResourceGroveler {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
