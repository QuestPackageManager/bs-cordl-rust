#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+TailoringInfo")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct TailoringInfo {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub LCID: i32,
    pub TailoringIndex: i32,
    pub TailoringCount: i32,
    pub FrenchSort: bool,
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+TailoringInfo")]
unsafe impl quest_hook::libil2cpp::Type for crate::Mono::Globalization::Unicode::TailoringInfo {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Mono.Globalization.Unicode";
    const CLASS_NAME: &'static str = "TailoringInfo";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Mono.Globalization.Unicode", "TailoringInfo")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "Mono.Globalization.Unicode", "TailoringInfo"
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
#[cfg(feature = "Mono+Globalization+Unicode+TailoringInfo")]
impl std::ops::Deref for crate::Mono::Globalization::Unicode::TailoringInfo {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Mono+Globalization+Unicode+TailoringInfo")]
impl std::ops::DerefMut for crate::Mono::Globalization::Unicode::TailoringInfo {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Mono+Globalization+Unicode+TailoringInfo")]
impl crate::Mono::Globalization::Unicode::TailoringInfo {
    pub fn New(
        lcid: i32,
        tailoringIndex: i32,
        tailoringCount: i32,
        frenchSort: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(i32, i32, i32, bool), (), (), 4usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(
                &mut *__cordl_object,
                (lcid, tailoringIndex, tailoringCount, frenchSort),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        lcid: i32,
        tailoringIndex: i32,
        tailoringCount: i32,
        frenchSort: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (i32, i32, i32, bool),
                            (),
                            quest_hook::libil2cpp::Void,
                            4usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (lcid, tailoringIndex, tailoringCount, frenchSort))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+TailoringInfo")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Mono::Globalization::Unicode::TailoringInfo
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+TailoringInfo")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Mono::Globalization::Unicode::TailoringInfo
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
